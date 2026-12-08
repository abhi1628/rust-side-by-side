//! Aggregating entries in constant memory (apart from the per-path and
//! per-IP counters, which grow with the number of *distinct* values).

use std::collections::HashMap;
use std::io::{self, BufRead};

use serde::Serialize;

use crate::parse::{Entry, parse_line};

/// Latencies are counted in 1 ms buckets up to this value; slower requests
/// share the last bucket. Percentiles from a histogram need no sorting and
/// no memory per request.
const MAX_TRACKED_MS: usize = 10_000;

#[derive(Debug, Clone)]
pub struct Stats {
    pub lines: u64,
    pub malformed: u64,
    pub bytes: u64,
    pub status: [u64; 6], // index = first digit: 1xx..5xx
    pub by_hour: [u64; 24],
    paths: HashMap<String, u64>,
    ips: HashMap<String, u64>,
    latency_hist: Vec<u64>,
    latency_count: u64,
    latency_max: u32,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            lines: 0,
            malformed: 0,
            bytes: 0,
            status: [0; 6],
            by_hour: [0; 24],
            paths: HashMap::new(),
            ips: HashMap::new(),
            latency_hist: vec![0; MAX_TRACKED_MS + 1],
            latency_count: 0,
            latency_max: 0,
        }
    }
}

/// Increment a counter keyed by a borrowed string, allocating an owned key
/// only the first time we see it. `entry()` would allocate on every call.
fn bump(map: &mut HashMap<String, u64>, key: &str) {
    if let Some(count) = map.get_mut(key) {
        *count += 1;
    } else {
        map.insert(key.to_owned(), 1);
    }
}

fn top_n(map: &HashMap<String, u64>, n: usize) -> Vec<(String, u64)> {
    let mut items: Vec<(&String, &u64)> = map.iter().collect();
    // Highest count first; ties broken alphabetically so output is stable.
    items.sort_unstable_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    items.into_iter().take(n).map(|(k, v)| (k.clone(), *v)).collect()
}

impl Stats {
    pub fn record(&mut self, e: &Entry<'_>) {
        self.bytes += e.bytes;
        self.status[usize::from(e.status / 100)] += 1;
        self.by_hour[usize::from(e.hour)] += 1;
        bump(&mut self.paths, e.path);
        bump(&mut self.ips, e.ip);
        if let Some(ms) = e.latency_ms {
            let bucket = (ms as usize).min(MAX_TRACKED_MS);
            self.latency_hist[bucket] += 1;
            self.latency_count += 1;
            self.latency_max = self.latency_max.max(ms);
        }
    }

    /// Feed one raw line. Malformed lines are counted, not fatal.
    pub fn feed(&mut self, line: &str) {
        self.lines += 1;
        match parse_line(line) {
            Some(entry) => self.record(&entry),
            None => self.malformed += 1,
        }
    }

    pub fn parsed(&self) -> u64 {
        self.lines - self.malformed
    }

    /// The smallest latency (in ms) such that at least `p` percent of
    /// requests were at or below it. "Nearest rank" definition.
    pub fn percentile(&self, p: f64) -> Option<u32> {
        if self.latency_count == 0 {
            return None;
        }
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let rank = ((p / 100.0) * self.latency_count as f64).ceil().max(1.0) as u64;
        let mut seen = 0;
        for (ms, &count) in self.latency_hist.iter().enumerate() {
            seen += count;
            if seen >= rank {
                return u32::try_from(ms).ok();
            }
        }
        Some(self.latency_max)
    }

    pub fn summary(&self, top: usize) -> Summary {
        let busiest = self.by_hour.iter().enumerate().max_by_key(|&(h, &n)| (n, std::cmp::Reverse(h)));
        Summary {
            lines: self.lines,
            parsed: self.parsed(),
            malformed: self.malformed,
            bytes: self.bytes,
            status: StatusCounts {
                info: self.status[1],
                success: self.status[2],
                redirect: self.status[3],
                client_error: self.status[4],
                server_error: self.status[5],
            },
            top_paths: top_n(&self.paths, top),
            top_ips: top_n(&self.ips, top),
            unique_ips: self.ips.len(),
            latency: (self.latency_count > 0).then(|| Latency {
                p50: self.percentile(50.0).unwrap_or(0),
                p95: self.percentile(95.0).unwrap_or(0),
                p99: self.percentile(99.0).unwrap_or(0),
                max: self.latency_max,
            }),
            busiest_hour: busiest.filter(|(_, n)| **n > 0).map(|(h, n)| (u8::try_from(h).unwrap_or(0), *n)),
        }
    }
}

impl Stats {
    /// Reads line by line, reusing one buffer. Memory use doesn't depend on
    /// file size, so a 20 GB log is fine.
    pub fn read_from<R: BufRead>(&mut self, mut reader: R) -> io::Result<()> {
        let mut buf = Vec::with_capacity(512);
        loop {
            buf.clear();
            if reader.read_until(b'\n', &mut buf)? == 0 {
                return Ok(());
            }
            // Logs occasionally contain invalid UTF-8 (bots send anything).
            // Lossy conversion keeps going instead of aborting the whole run.
            let line = String::from_utf8_lossy(&buf);
            self.feed(line.trim_end_matches(['\n', '\r']));
        }
    }
}

/// Analyses everything `reader` yields.
pub fn analyze<R: BufRead>(reader: R) -> io::Result<Stats> {
    let mut stats = Stats::default();
    stats.read_from(reader)?;
    Ok(stats)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StatusCounts {
    pub info: u64,
    pub success: u64,
    pub redirect: u64,
    pub client_error: u64,
    pub server_error: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Latency {
    pub p50: u32,
    pub p95: u32,
    pub p99: u32,
    pub max: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Summary {
    pub lines: u64,
    pub parsed: u64,
    pub malformed: u64,
    pub bytes: u64,
    pub status: StatusCounts,
    pub top_paths: Vec<(String, u64)>,
    pub top_ips: Vec<(String, u64)>,
    pub unique_ips: usize,
    pub latency: Option<Latency>,
    pub busiest_hour: Option<(u8, u64)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(ip: &str, path: &str, status: u16, latency: &str) -> String {
        format!(
            r#"{ip} - - [08/Dec/2026:10:00:00 +0530] "GET {path} HTTP/1.1" {status} 100 "-" "t" {latency}"#
        )
    }

    #[test]
    fn counts_and_tops() {
        let log = [
            line("1.1.1.1", "/a", 200, "0.010"),
            line("1.1.1.1", "/a?x=1", 200, "0.020"),
            line("2.2.2.2", "/b", 404, "0.030"),
            "garbage".to_string(),
            line("3.3.3.3", "/a", 503, "0.040"),
        ]
        .join("\n");
        let s = analyze(log.as_bytes()).unwrap().summary(2);
        assert_eq!((s.lines, s.parsed, s.malformed), (5, 4, 1));
        assert_eq!(s.status.success, 2);
        assert_eq!(s.status.client_error, 1);
        assert_eq!(s.status.server_error, 1);
        assert_eq!(s.top_paths, [("/a".to_string(), 3), ("/b".to_string(), 1)]);
        assert_eq!(s.top_ips[0], ("1.1.1.1".to_string(), 2));
        assert_eq!(s.unique_ips, 3);
        assert_eq!(s.busiest_hour, Some((10, 4)));
        assert_eq!(s.bytes, 400);
    }

    #[test]
    fn percentiles_use_nearest_rank() {
        let mut stats = Stats::default();
        for ms in 1..=100 {
            stats.feed(&line("1.1.1.1", "/", 200, &format!("{:.3}", f64::from(ms) / 1000.0)));
        }
        assert_eq!(stats.percentile(50.0), Some(50));
        assert_eq!(stats.percentile(95.0), Some(95));
        assert_eq!(stats.percentile(99.0), Some(99));
        assert_eq!(stats.percentile(100.0), Some(100));
    }

    #[test]
    fn empty_input_is_fine() {
        let s = analyze(&b""[..]).unwrap().summary(5);
        assert_eq!(s.lines, 0);
        assert!(s.latency.is_none());
        assert!(s.busiest_hour.is_none());
    }

    #[test]
    fn invalid_utf8_is_counted_not_fatal() {
        let mut bytes = line("1.1.1.1", "/ok", 200, "0.001").into_bytes();
        bytes.extend_from_slice(b"\n\xff\xfe broken\n");
        let s = analyze(&bytes[..]).unwrap().summary(5);
        assert_eq!((s.lines, s.malformed), (2, 1));
    }
}
