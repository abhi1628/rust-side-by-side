//! End-to-end tests: run the real binary against a temporary task file.

use std::path::PathBuf;
use std::process::{Command, Output};

struct Sandbox {
    file: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("tasks-cli-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self { file: dir.join("tasks.json") }
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_tasks"))
            .args(args)
            .env("TASKS_FILE", &self.file)
            .env("TASKS_TODAY", "2026-12-08")
            .output()
            .expect("failed to run binary")
    }

    fn ok(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(out.status.success(), "{args:?} failed: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap()
    }
}

#[test]
fn add_list_done_flow() {
    let s = Sandbox::new("flow");
    assert_eq!(
        s.ok(&["add", "Submit", "DBMS", "assignment", "-p", "high", "-d", "2026-12-05", "-t", "college"]),
        "Added #1: Submit DBMS assignment\n"
    );
    s.ok(&["add", "Call home"]);
    s.ok(&["add", "Book train tickets", "--due", "2026-12-20", "--tag", "travel"]);

    let list = s.ok(&["list"]);
    let lines: Vec<&str> = list.lines().collect();
    assert_eq!(lines.len(), 4, "{list}");
    // Overdue task first, marked with '!'
    assert!(lines[1].contains("2026-12-05!") && lines[1].contains("Submit DBMS assignment"), "{list}");
    // No due date sorts last
    assert!(lines[3].contains("Call home"), "{list}");

    s.ok(&["done", "1"]);
    assert!(!s.ok(&["list"]).contains("Submit DBMS"));
    assert!(s.ok(&["list", "--all"]).contains("[x]"));
    assert!(s.ok(&["stats"]).starts_with("3 tasks: 1 done, 2 open, 0 overdue"));
}

#[test]
fn filters_by_tag_and_priority() {
    let s = Sandbox::new("filters");
    s.ok(&["add", "a", "-t", "college", "-p", "low"]);
    s.ok(&["add", "b", "-t", "gym", "-p", "high"]);
    let by_tag = s.ok(&["ls", "--tag", "COLLEGE"]);
    assert!(by_tag.contains(" a ") || by_tag.contains(" a  "), "{by_tag}");
    assert!(!by_tag.contains("#gym"));
    let by_priority = s.ok(&["ls", "-p", "high"]);
    assert!(by_priority.contains("#gym") && !by_priority.contains("#college"));
}

#[test]
fn errors_are_friendly_and_exit_nonzero() {
    let s = Sandbox::new("errors");
    let out = s.run(&["done", "99"]);
    assert!(!out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stderr), "error: no task with id 99\n");

    let out = s.run(&["add", "x", "--due", "2026-02-30"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("invalid date"));
}

#[test]
fn clear_removes_only_finished() {
    let s = Sandbox::new("clear");
    s.ok(&["add", "one"]);
    s.ok(&["add", "two"]);
    s.ok(&["done", "2"]);
    assert_eq!(s.ok(&["clear"]), "Cleared 1 finished task\n");
    assert!(s.ok(&["ls", "-a"]).contains("one"));
}
