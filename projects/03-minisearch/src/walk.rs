//! Finding the files to index.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const EXTENSIONS: &[&str] = &["txt", "md", "rst", "rs", "py", "toml", "c", "h", "js", "ts", "java", "go"];
const SKIP_DIRS: &[&str] = &["target", "node_modules", "__pycache__", "venv"];
pub const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;

fn wanted(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| EXTENSIONS.contains(&e))
}

fn skipped_dir(path: &Path) -> bool {
    path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with('.') || SKIP_DIRS.contains(&n))
}

/// Recursively lists indexable files under `root`, sorted, so that document
/// ids are the same on every run (and in the Python version).
///
/// Uses an explicit stack instead of recursion: no risk of blowing the stack
/// on deep trees. Symlinks are not followed, which also rules out loops.
pub fn find_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() && !skipped_dir(&path) {
                stack.push(path);
            } else if kind.is_file() && wanted(&path) && entry.metadata()?.len() <= MAX_FILE_BYTES {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// `root/a/b.rs` -> `a/b.rs`, always with forward slashes.
pub fn relative(root: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(root).unwrap_or(path);
    rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}
