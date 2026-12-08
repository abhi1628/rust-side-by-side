//! `logscope`: streaming access-log analysis.
//!
//! The library is split from the CLI so that project 5 can wrap the exact
//! same code as a Python module.

pub mod parse;
pub mod report;
pub mod stats;

pub use parse::{Entry, parse_line};
pub use stats::{Stats, Summary, analyze};
