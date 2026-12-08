//! Turning a [`Summary`] into text for humans.

use std::fmt::Write;

use crate::stats::Summary;

/// 1234567 -> "1,234,567"
pub fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// 1536 -> "1.5 KiB"
#[allow(clippy::cast_precision_loss)]
pub fn human_bytes(n: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = n as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 { format!("{n} B") } else { format!("{value:.1} {}", UNITS[unit]) }
}

#[allow(clippy::cast_precision_loss)]
fn percent(part: u64, whole: u64) -> f64 {
    if whole == 0 { 0.0 } else { part as f64 * 100.0 / whole as f64 }
}

pub fn render(s: &Summary) -> String {
    let mut out = String::new();
    // Writing to a String can't fail, so the `unwrap`s below never fire.
    let w = &mut out;
    writeln!(
        w,
        "{} lines, {} parsed, {} malformed",
        thousands(s.lines),
        thousands(s.parsed),
        thousands(s.malformed)
    )
    .unwrap();
    writeln!(w, "{} served to {} unique clients", human_bytes(s.bytes), thousands(s.unique_ips as u64))
        .unwrap();

    writeln!(w, "\nstatus").unwrap();
    let st = &s.status;
    for (label, n) in [
        ("1xx", st.info),
        ("2xx", st.success),
        ("3xx", st.redirect),
        ("4xx", st.client_error),
        ("5xx", st.server_error),
    ] {
        if n > 0 {
            writeln!(w, "  {label}  {:>12}  {:>5.1}%", thousands(n), percent(n, s.parsed)).unwrap();
        }
    }

    for (title, rows) in [("top paths", &s.top_paths), ("top clients", &s.top_ips)] {
        if !rows.is_empty() {
            writeln!(w, "\n{title}").unwrap();
            for (key, n) in rows {
                writeln!(w, "  {:>12}  {key}", thousands(*n)).unwrap();
            }
        }
    }

    writeln!(w).unwrap();
    if let Some(l) = &s.latency {
        writeln!(
            w,
            "latency   p50 {} ms   p95 {} ms   p99 {} ms   max {} ms",
            l.p50,
            l.p95,
            l.p99,
            thousands(u64::from(l.max))
        )
        .unwrap();
    }
    if let Some((hour, n)) = s.busiest_hour {
        writeln!(w, "busiest   {hour:02}:00-{:02}:00 with {} requests", (hour + 1) % 24, thousands(n))
            .unwrap();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_separators() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1000), "1,000");
        assert_eq!(thousands(1_234_567), "1,234,567");
    }

    #[test]
    fn byte_units() {
        assert_eq!(human_bytes(512), "512 B");
        assert_eq!(human_bytes(1536), "1.5 KiB");
        assert_eq!(human_bytes(5 * 1024 * 1024 * 1024), "5.0 GiB");
    }
}
