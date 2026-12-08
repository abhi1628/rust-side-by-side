//! Loading, changing and saving the task list.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::date::Date;
use crate::task::{Priority, Task};

#[derive(Debug)]
pub enum StoreError {
    Io { path: PathBuf, source: io::Error },
    Corrupt { path: PathBuf, source: serde_json::Error },
    NotFound(u32),
    EmptyTitle,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "could not access {}: {source}", path.display()),
            Self::Corrupt { path, source } => {
                write!(f, "{} is not a valid task file: {source}", path.display())
            }
            Self::NotFound(id) => write!(f, "no task with id {id}"),
            Self::EmptyTitle => write!(f, "a task needs a title"),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Corrupt { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// What gets written to disk. A version field makes future format changes possible.
#[derive(Debug, Default, Serialize, Deserialize)]
struct FileFormat {
    version: u32,
    next_id: u32,
    tasks: Vec<Task>,
}

/// Options for a new task. Everything except the title is optional.
#[derive(Debug, Default)]
pub struct NewTask {
    pub title: String,
    pub priority: Priority,
    pub due: Option<Date>,
    pub tags: Vec<String>,
}

#[derive(Debug)]
pub struct Store {
    path: PathBuf,
    data: FileFormat,
}

impl Store {
    /// Opens the task file, or starts an empty list if it doesn't exist yet.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, StoreError> {
        let path = path.into();
        let data = match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|source| StoreError::Corrupt { path: path.clone(), source })?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                FileFormat { version: 1, next_id: 1, tasks: vec![] }
            }
            Err(source) => return Err(StoreError::Io { path, source }),
        };
        Ok(Self { path, data })
    }

    /// Writes to a temporary file first and then renames it over the old one.
    /// A crash halfway through can never leave you with half a JSON file.
    pub fn save(&self) -> Result<(), StoreError> {
        let io_err = |source| StoreError::Io { path: self.path.clone(), source };
        if let Some(dir) = self.path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(dir).map_err(io_err)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(&self.data).expect("tasks always serialize");
        fs::write(&tmp, json + "\n").map_err(io_err)?;
        fs::rename(&tmp, &self.path).map_err(io_err)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn tasks(&self) -> &[Task] {
        &self.data.tasks
    }

    pub fn add(&mut self, new: NewTask, today: Date) -> Result<&Task, StoreError> {
        let NewTask { title, priority, due, tags } = new;
        let title = title.trim();
        if title.is_empty() {
            return Err(StoreError::EmptyTitle);
        }
        let mut tags: Vec<String> = tags.into_iter().map(|t| t.trim().to_lowercase()).collect();
        tags.sort();
        tags.dedup();

        let task = Task {
            id: self.data.next_id,
            title: title.to_string(),
            priority,
            due,
            tags,
            done: false,
            created: today,
        };
        self.data.next_id += 1;
        self.data.tasks.push(task);
        Ok(self.data.tasks.last().expect("just pushed"))
    }

    fn find_mut(&mut self, id: u32) -> Result<&mut Task, StoreError> {
        self.data.tasks.iter_mut().find(|t| t.id == id).ok_or(StoreError::NotFound(id))
    }

    pub fn set_done(&mut self, id: u32, done: bool) -> Result<&Task, StoreError> {
        let task = self.find_mut(id)?;
        task.done = done;
        Ok(task)
    }

    pub fn remove(&mut self, id: u32) -> Result<Task, StoreError> {
        let index = self.data.tasks.iter().position(|t| t.id == id).ok_or(StoreError::NotFound(id))?;
        Ok(self.data.tasks.remove(index))
    }

    /// Removes every finished task and returns how many were removed.
    pub fn clear_done(&mut self) -> usize {
        let before = self.data.tasks.len();
        self.data.tasks.retain(|t| !t.done);
        before - self.data.tasks.len()
    }
}

/// Sort order for `list`: unfinished first, then overdue/soonest due date,
/// then highest priority, then oldest id.
pub fn display_order(a: &Task, b: &Task) -> std::cmp::Ordering {
    a.done
        .cmp(&b.done)
        .then_with(|| match (a.due, b.due) {
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        })
        .then_with(|| b.priority.cmp(&a.priority))
        .then_with(|| a.id.cmp(&b.id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn today() -> Date {
        "2026-12-08".parse().unwrap()
    }

    fn temp_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tasks-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("tasks.json")
    }

    #[test]
    fn missing_file_means_empty_list() {
        let store = Store::open(temp_path("missing")).unwrap();
        assert!(store.tasks().is_empty());
    }

    #[test]
    fn add_save_reload_round_trip() {
        let path = temp_path("roundtrip");
        let mut store = Store::open(&path).unwrap();
        store
            .add(
                NewTask {
                    title: "  Revise OS notes ".into(),
                    priority: Priority::High,
                    due: Some("2026-12-10".parse().unwrap()),
                    tags: vec!["College".into(), "college".into(), "exam".into()],
                },
                today(),
            )
            .unwrap();
        store.save().unwrap();

        let reloaded = Store::open(&path).unwrap();
        let task = &reloaded.tasks()[0];
        assert_eq!(task.title, "Revise OS notes");
        assert_eq!(task.tags, ["college", "exam"]);
        assert_eq!(task.priority, Priority::High);
    }

    #[test]
    fn ids_are_never_reused() {
        let mut store = Store::open(temp_path("ids")).unwrap();
        let first = store.add(NewTask { title: "a".into(), ..Default::default() }, today()).unwrap().id;
        store.remove(first).unwrap();
        let second = store.add(NewTask { title: "b".into(), ..Default::default() }, today()).unwrap().id;
        assert_ne!(first, second);
    }

    #[test]
    fn empty_title_is_rejected() {
        let mut store = Store::open(temp_path("empty")).unwrap();
        let err = store.add(NewTask { title: "   ".into(), ..Default::default() }, today());
        assert!(matches!(err, Err(StoreError::EmptyTitle)));
    }

    #[test]
    fn unknown_id_is_an_error_not_a_panic() {
        let mut store = Store::open(temp_path("unknown")).unwrap();
        assert!(matches!(store.set_done(42, true), Err(StoreError::NotFound(42))));
        assert!(matches!(store.remove(42), Err(StoreError::NotFound(42))));
    }

    #[test]
    fn corrupt_file_is_reported() {
        let path = temp_path("corrupt");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ not json").unwrap();
        assert!(matches!(Store::open(&path), Err(StoreError::Corrupt { .. })));
    }

    #[test]
    fn clear_done_only_removes_finished_tasks() {
        let mut store = Store::open(temp_path("clear")).unwrap();
        for title in ["a", "b", "c"] {
            store.add(NewTask { title: title.into(), ..Default::default() }, today()).unwrap();
        }
        store.set_done(2, true).unwrap();
        assert_eq!(store.clear_done(), 1);
        let left: Vec<u32> = store.tasks().iter().map(|t| t.id).collect();
        assert_eq!(left, [1, 3]);
    }
}
