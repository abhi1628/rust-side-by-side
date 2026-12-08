//! The inverted index: for every term, which documents contain it and how often.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;

use serde::{Deserialize, Serialize};

use crate::tokenize::{query_terms, terms};
use crate::walk::{find_files, relative};

/// BM25 tuning constants. These are the textbook defaults.
const K1: f64 = 1.2;
const B: f64 = 0.75;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Doc {
    /// Path relative to the indexed root, with `/` separators.
    pub path: String,
    /// Number of terms in the document.
    pub len: u32,
}

/// `(doc id, term frequency)`, sorted by doc id.
pub type Posting = (u32, u32);

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Index {
    pub root: PathBuf,
    pub docs: Vec<Doc>,
    pub terms: HashMap<String, Vec<Posting>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hit {
    pub path: String,
    pub score: f64,
}

/// What one worker thread produces: documents numbered from 0, plus postings.
#[derive(Default)]
struct Partial {
    docs: Vec<Doc>,
    terms: HashMap<String, Vec<Posting>>,
}

fn index_file(text: &str, doc_id: u32, out: &mut HashMap<String, Vec<Posting>>) -> u32 {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let mut len = 0;
    for term in terms(text) {
        *counts.entry(term).or_insert(0) += 1;
        len += 1;
    }
    for (term, tf) in counts {
        out.entry(term).or_default().push((doc_id, tf));
    }
    len
}

fn index_chunk(files: &[(String, PathBuf)]) -> Partial {
    let mut partial = Partial::default();
    for (rel, path) in files {
        // Unreadable files are skipped rather than failing the whole build.
        let Ok(bytes) = fs::read(path) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        let id = u32::try_from(partial.docs.len()).expect("fewer than 4 billion files");
        let len = index_file(&text, id, &mut partial.terms);
        partial.docs.push(Doc { path: rel.clone(), len });
    }
    partial
}

impl Index {
    /// Indexes every matching file under `root` using `threads` worker threads.
    ///
    /// Each thread builds its own small index for a contiguous slice of the
    /// file list: no locks, no shared state. Afterwards the partial indexes
    /// are merged, shifting each one's doc ids by the number of docs before it.
    pub fn build(root: &Path, threads: usize) -> io::Result<Self> {
        let mut files: Vec<(String, PathBuf)> =
            find_files(root)?.into_iter().map(|p| (relative(root, &p), p)).collect();
        files.sort_unstable_by(|a, b| a.0.cmp(&b.0));

        let threads = threads.max(1);
        let chunk_size = files.len().div_ceil(threads).max(1);
        let partials: Vec<Partial> = thread::scope(|s| {
            let handles: Vec<_> =
                files.chunks(chunk_size).map(|chunk| s.spawn(|| index_chunk(chunk))).collect();
            handles.into_iter().map(|h| h.join().expect("indexing thread panicked")).collect()
        });

        let mut index = Index { root: root.to_path_buf(), ..Default::default() };
        for partial in partials {
            let offset = u32::try_from(index.docs.len()).expect("fewer than 4 billion files");
            index.docs.extend(partial.docs);
            for (term, postings) in partial.terms {
                index
                    .terms
                    .entry(term)
                    .or_default()
                    .extend(postings.into_iter().map(|(doc, tf)| (doc + offset, tf)));
            }
        }
        // Chunks were merged in order, so postings are already sorted by doc id.
        Ok(index)
    }

    #[allow(clippy::cast_precision_loss)]
    fn avg_doc_len(&self) -> f64 {
        if self.docs.is_empty() {
            return 0.0;
        }
        self.docs.iter().map(|d| f64::from(d.len)).sum::<f64>() / self.docs.len() as f64
    }

    /// Ranks documents with BM25, the scoring function behind Lucene,
    /// Elasticsearch and most search boxes you've used.
    #[allow(clippy::cast_precision_loss)]
    pub fn search(&self, query: &str, limit: usize) -> Vec<Hit> {
        let n = self.docs.len() as f64;
        let avg_len = self.avg_doc_len();
        let mut scores: HashMap<u32, f64> = HashMap::new();

        for term in query_terms(query) {
            let Some(postings) = self.terms.get(&term) else { continue };
            let df = postings.len() as f64;
            let idf = ((n - df + 0.5) / (df + 0.5) + 1.0).ln();
            for &(doc, tf) in postings {
                let tf = f64::from(tf);
                let len = f64::from(self.docs[doc as usize].len);
                let norm = tf * (K1 + 1.0) / (tf + K1 * (1.0 - B + B * len / avg_len));
                *scores.entry(doc).or_insert(0.0) += idf * norm;
            }
        }

        let mut hits: Vec<Hit> = scores
            .into_iter()
            .map(|(doc, score)| Hit { path: self.docs[doc as usize].path.clone(), score })
            .collect();
        hits.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.path.cmp(&b.path)));
        hits.truncate(limit);
        hits
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let file = io::BufWriter::new(fs::File::create(path)?);
        serde_json::to_writer(file, self).map_err(io::Error::other)
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        let file = io::BufReader::new(fs::File::open(path)?);
        serde_json::from_reader(file).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    pub fn term_count(&self) -> usize {
        self.terms.len()
    }
}

/// The first line of `text` that contains any query term, trimmed for display.
pub fn snippet(text: &str, query: &str, max_chars: usize) -> Option<String> {
    let wanted = query_terms(query);
    let line = text.lines().find(|line| terms(line).any(|t| wanted.contains(&t)))?;
    let line = line.trim();
    if line.chars().count() <= max_chars {
        Some(line.to_string())
    } else {
        Some(line.chars().take(max_chars).collect::<String>() + "...")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corpus(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("minisearch-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (path, text) in files {
            let full = root.join(path);
            fs::create_dir_all(full.parent().unwrap()).unwrap();
            fs::write(full, text).unwrap();
        }
        root
    }

    const FILES: &[(&str, &str)] = &[
        ("ownership.md", "Ownership: every value has one owner. Ownership moves on assignment."),
        ("borrowing.md", "Borrowing lets you use a value without taking ownership."),
        ("notes/async.md", "Async Rust uses futures and an executor such as tokio."),
        ("notes/skip.bin", "ownership ownership ownership"),
        (".hidden/secret.md", "ownership"),
        ("target/debug/out.txt", "ownership"),
    ];

    #[test]
    fn finds_only_wanted_files_in_sorted_order() {
        let root = corpus("walk", FILES);
        let index = Index::build(&root, 2).unwrap();
        let paths: Vec<&str> = index.docs.iter().map(|d| d.path.as_str()).collect();
        assert_eq!(paths, ["borrowing.md", "notes/async.md", "ownership.md"]);
    }

    #[test]
    fn ranking_prefers_more_relevant_docs() {
        let root = corpus("rank", FILES);
        let index = Index::build(&root, 2).unwrap();
        let hits = index.search("ownership", 10);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].path, "ownership.md");
        assert!(hits[0].score > hits[1].score);
        assert!(index.search("nonexistentword", 10).is_empty());
    }

    #[test]
    fn thread_count_does_not_change_results() {
        let root = corpus("threads", FILES);
        let one = Index::build(&root, 1).unwrap();
        let many = Index::build(&root, 8).unwrap();
        assert_eq!(one.docs, many.docs);
        assert_eq!(one.search("value ownership tokio", 10), many.search("value ownership tokio", 10));
    }

    #[test]
    fn save_and_load_round_trip() {
        let root = corpus("save", FILES);
        let index = Index::build(&root, 2).unwrap();
        let file = root.join("index.json");
        index.save(&file).unwrap();
        let loaded = Index::load(&file).unwrap();
        assert_eq!(loaded.search("borrowing", 5), index.search("borrowing", 5));
    }

    #[test]
    fn snippet_finds_matching_line() {
        let text = "first line\n  Rust has a borrow checker  \nlast";
        assert_eq!(snippet(text, "BORROW", 80).as_deref(), Some("Rust has a borrow checker"));
        assert_eq!(snippet(text, "borrow", 8).as_deref(), Some("Rust has..."));
        assert_eq!(snippet(text, "python", 80), None);
    }
}
