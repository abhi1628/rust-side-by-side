//! `minisearch`: a small full-text search engine.
//!
//! Project 4 (`searchd`) puts this exact library behind an HTTP API.

pub mod index;
pub mod tokenize;
pub mod walk;

pub use index::{Hit, Index, snippet};
