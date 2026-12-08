//! Lesson 09: errors are values. `Result` instead of exceptions.

use std::collections::HashMap;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct Config {
    host: String,
    port: u16,
    workers: u8,
}

/// Every way parsing can fail, in one type. Callers can match on it.
#[derive(Debug)]
enum ConfigError {
    MalformedLine { line_no: usize, line: String },
    MissingKey(&'static str),
    BadNumber { key: &'static str, source: ParseIntError },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedLine { line_no, line } => {
                write!(f, "line {line_no}: expected key=value, got {line:?}")
            }
            Self::MissingKey(key) => write!(f, "missing required key {key:?}"),
            Self::BadNumber { key, source } => write!(f, "{key:?} is not a valid number: {source}"),
        }
    }
}

impl std::error::Error for ConfigError {}

fn parse_pairs(text: &str) -> Result<HashMap<&str, &str>, ConfigError> {
    let mut pairs = HashMap::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(ConfigError::MalformedLine { line_no: i + 1, line: line.to_string() });
        };
        pairs.insert(key.trim(), value.trim());
    }
    Ok(pairs)
}

fn required<'a>(pairs: &HashMap<&str, &'a str>, key: &'static str) -> Result<&'a str, ConfigError> {
    pairs.get(key).copied().ok_or(ConfigError::MissingKey(key))
}

fn parse_config(text: &str) -> Result<Config, ConfigError> {
    // `?` means: if this is an Err, return it from *this* function right now.
    let pairs = parse_pairs(text)?;

    let host = required(&pairs, "host")?.to_string();
    let port = required(&pairs, "port")?
        .parse::<u16>()
        .map_err(|source| ConfigError::BadNumber { key: "port", source })?;
    // Optional key with a default.
    let workers = match pairs.get("workers") {
        Some(w) => w.parse::<u8>().map_err(|source| ConfigError::BadNumber { key: "workers", source })?,
        None => 4,
    };

    Ok(Config { host, port, workers })
}

fn main() {
    let inputs = [
        "host = localhost\nport = 8080\n# comment\nworkers = 8",
        "host = localhost\nport = 80800",
        "host = localhost",
        "host localhost",
    ];

    for text in inputs {
        match parse_config(text) {
            Ok(cfg) => println!("ok:  {}:{} with {} workers", cfg.host, cfg.port, cfg.workers),
            Err(e) => println!("err: {e}"),
        }
    }
}
