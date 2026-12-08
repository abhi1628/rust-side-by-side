"""Run with: python3 -m pytest projects/01-tasks/python"""

from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

import pytest

SCRIPT = Path(__file__).with_name("tasks.py")


@pytest.fixture
def run(tmp_path: Path):
    env = {**os.environ, "TASKS_FILE": str(tmp_path / "tasks.json"), "TASKS_TODAY": "2026-12-08"}

    def _run(*args: str, ok: bool = True) -> subprocess.CompletedProcess[str]:
        result = subprocess.run([sys.executable, str(SCRIPT), *args], env=env, capture_output=True, text=True)
        if ok:
            assert result.returncode == 0, result.stderr
        return result

    _run.file = tmp_path / "tasks.json"  # type: ignore[attr-defined]
    return _run


def test_add_list_done_flow(run) -> None:
    out = run("add", "Submit", "DBMS", "assignment", "-p", "high", "-d", "2026-12-05", "-t", "college")
    assert out.stdout == "Added #1: Submit DBMS assignment\n"
    run("add", "Call home")
    run("add", "Book train tickets", "--due", "2026-12-20", "--tag", "travel")

    lines = run("list").stdout.splitlines()
    assert len(lines) == 4
    assert "2026-12-05!" in lines[1] and "Submit DBMS assignment" in lines[1]
    assert "Call home" in lines[3]

    run("done", "1")
    assert "Submit DBMS" not in run("list").stdout
    assert "[x]" in run("list", "--all").stdout
    assert run("stats").stdout.startswith("3 tasks: 1 done, 2 open, 0 overdue")


def test_file_format_matches_rust(run) -> None:
    run("add", "a", "-t", "B", "-t", "b", "-p", "h")
    data = json.loads(run.file.read_text())
    assert data == {
        "version": 1,
        "next_id": 2,
        "tasks": [
            {"id": 1, "title": "a", "priority": "high", "tags": ["b"], "done": False, "created": "2026-12-08"}
        ],
    }


def test_errors_exit_nonzero(run) -> None:
    out = run("done", "99", ok=False)
    assert out.returncode == 1
    assert out.stderr == "error: no task with id 99\n"
    out = run("add", "x", "--due", "2026-02-30", ok=False)
    assert out.returncode != 0
    assert "invalid date" in out.stderr


def test_clear_removes_only_finished(run) -> None:
    run("add", "one")
    run("add", "two")
    run("done", "2")
    assert run("clear").stdout == "Cleared 1 finished task\n"
    assert "one" in run("ls", "-a").stdout
