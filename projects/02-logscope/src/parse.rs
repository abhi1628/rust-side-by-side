//! Parsing one line of an Nginx/Apache "combined" access log.
//!
//! ```text
//! 203.0.113.9 - - [08/Dec/2026:14:03:11 +0530] "GET /api/orders?page=2 HTTP/1.1" 200 1532 "-" "curl/8.5" 0.042
//! ```
//!
//! The trailing request time (seconds) is optional; Nginx adds it when the
//! log format includes `$request_time`.
//!
//! Nothing here allocates. Every `&str` in [`Entry`] points back into the
//! line that was passed in, which is why `Entry` carries a lifetime.

/// One parsed request. Borrowed from the input line, see lesson 13.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Entry<'a> {
    pub ip: &'a str,
    pub hour: u8,
    pub method: &'a str,
    pub path: &'a str,
    pub status: u16,
    pub bytes: u64,
    pub latency_ms: Option<u32>,
}

/// Returns `(inside, rest)` for text that starts with `open` and ends at `close`.
fn delimited(s: &str, open: char, close: char) -> Option<(&str, &str)> {
    let s = s.strip_prefix(open)?;
    let end = s.find(close)?;
    Some((&s[..end], s[end + close.len_utf8()..].trim_start()))
}

/// Parses a line, or returns `None` if it doesn't look like a combined log line.
pub fn parse_line(line: &str) -> Option<Entry<'_>> {
    // ip, ident, user
    let mut fields = line.splitn(4, ' ');
    let ip = fields.next().filter(|s| !s.is_empty())?;
    let _ident = fields.next()?;
    let _user = fields.next()?;
    let rest = fields.next()?;

    // [08/Dec/2026:14:03:11 +0530]  -> hour is the two digits after the first ':'
    let (time, rest) = delimited(rest, '[', ']')?;
    let colon = time.find(':')?;
    let hour: u8 = time.get(colon + 1..colon + 3)?.parse().ok().filter(|h| *h < 24)?;

    // "GET /path?query HTTP/1.1"
    let (request, rest) = delimited(rest, '"', '"')?;
    let mut parts = request.split(' ');
    let method = parts.next().filter(|m| !m.is_empty())?;
    let target = parts.next()?;
    let path = target.split_once('?').map_or(target, |(p, _)| p);

    // 200 1532
    let mut nums = rest.splitn(3, ' ');
    let status: u16 = nums.next()?.parse().ok().filter(|s| (100..600).contains(s))?;
    let bytes = match nums.next()? {
        "-" => 0,
        b => b.parse().ok()?,
    };

    // "referer" "user agent" [request_time]
    let rest = nums.next().unwrap_or("");
    let latency_ms = delimited(rest, '"', '"')
        .and_then(|(_, r)| delimited(r, '"', '"'))
        .and_then(|(_, r)| r.split_whitespace().next())
        .and_then(|t| t.parse::<f64>().ok())
        .filter(|t| t.is_finite() && *t >= 0.0)
        .map(seconds_to_ms);

    Some(Entry { ip, hour, method, path, status, bytes, latency_ms })
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn seconds_to_ms(secs: f64) -> u32 {
    // Saturating cast: anything absurdly large becomes u32::MAX.
    (secs * 1000.0).round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: &str = r#"203.0.113.9 - - [08/Dec/2026:14:03:11 +0530] "GET /api/orders?page=2 HTTP/1.1" 200 1532 "-" "curl/8.5" 0.042"#;

    #[test]
    fn parses_a_full_line() {
        let e = parse_line(LINE).unwrap();
        assert_eq!(e.ip, "203.0.113.9");
        assert_eq!(e.hour, 14);
        assert_eq!(e.method, "GET");
        assert_eq!(e.path, "/api/orders");
        assert_eq!(e.status, 200);
        assert_eq!(e.bytes, 1532);
        assert_eq!(e.latency_ms, Some(42));
    }

    #[test]
    fn latency_is_optional_and_bytes_can_be_dash() {
        let line = r#"10.0.0.1 - alice [01/Jan/2026:00:59:59 +0000] "POST /login HTTP/2.0" 302 - "https://x.test/" "Mozilla/5.0 (X11; Linux)""#;
        let e = parse_line(line).unwrap();
        assert_eq!((e.hour, e.status, e.bytes, e.latency_ms), (0, 302, 0, None));
        assert_eq!(e.path, "/login");
    }

    #[test]
    fn user_agent_with_spaces_does_not_confuse_latency() {
        let line = r#"1.2.3.4 - - [08/Dec/2026:09:00:00 +0530] "GET / HTTP/1.1" 200 10 "-" "Mozilla/5.0 (Windows NT 10.0; Win64)" 1.5"#;
        assert_eq!(parse_line(line).unwrap().latency_ms, Some(1500));
    }

    #[test]
    fn rejects_garbage() {
        for bad in [
            "",
            "hello world",
            r#"1.2.3.4 - - [bad time] "GET / HTTP/1.1" 200 1 "-" "-""#,
            r#"1.2.3.4 - - [08/Dec/2026:25:00:00 +0530] "GET / HTTP/1.1" 200 1 "-" "-""#,
            r#"1.2.3.4 - - [08/Dec/2026:10:00:00 +0530] "GET / HTTP/1.1" 999 1 "-" "-""#,
            r#"1.2.3.4 - - [08/Dec/2026:10:00:00 +0530] "GET / HTTP/1.1" 200 lots "-" "-""#,
            r#"1.2.3.4 - - [08/Dec/2026:10:00:00 +0530] "" 200 1 "-" "-""#,
        ] {
            assert!(parse_line(bad).is_none(), "should reject: {bad}");
        }
    }

    #[test]
    fn negative_or_nan_latency_is_ignored() {
        let line = r#"1.2.3.4 - - [08/Dec/2026:09:00:00 +0530] "GET / HTTP/1.1" 200 10 "-" "-" NaN"#;
        assert_eq!(parse_line(line).unwrap().latency_ms, None);
    }
}
