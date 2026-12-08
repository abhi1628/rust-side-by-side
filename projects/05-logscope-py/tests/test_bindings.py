"""Run after `maturin develop --release`:

    python3 -m pytest projects/05-logscope-py/tests

The key test: the Rust module and the pure-Python logscope from project 2
must produce *identical* summaries for the same input.
"""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

logscope_rs = pytest.importorskip("logscope_rs", reason="build it first: maturin develop --release")

PROJECT2 = Path(__file__).resolve().parents[2] / "02-logscope"
sys.path.insert(0, str(PROJECT2 / "python"))
sys.path.insert(0, str(PROJECT2 / "scripts"))
import logscope  # noqa: E402  (the pure-Python twin)

LINE = '203.0.113.9 - - [08/Dec/2026:14:03:11 +0530] "GET /api/orders?page=2 HTTP/1.1" 200 1532 "-" "curl/8.5" 0.042'


def test_parse_line() -> None:
    assert logscope_rs.parse_line(LINE) == {
        "ip": "203.0.113.9",
        "hour": 14,
        "method": "GET",
        "path": "/api/orders",
        "status": 200,
        "bytes": 1532,
        "latency_ms": 42,
    }
    assert logscope_rs.parse_line("nonsense") is None


@pytest.fixture(scope="module")
def sample_log(tmp_path_factory: pytest.TempPathFactory) -> Path:
    import subprocess

    path = tmp_path_factory.mktemp("logs") / "access.log"
    with open(path, "w") as f:
        subprocess.run(
            [sys.executable, str(PROJECT2 / "scripts" / "gen_logs.py"), "--lines", "20000"],
            stdout=f,
            check=True,
        )
    return path


def normalise(summary: dict) -> dict:
    # Python gives tuples for top lists in one version and lists in the other;
    # compare the data, not the container type.
    out = dict(summary)
    out["top_paths"] = [list(x) for x in summary["top_paths"]]
    out["top_ips"] = [list(x) for x in summary["top_ips"]]
    out["busiest_hour"] = list(summary["busiest_hour"]) if summary["busiest_hour"] else None
    return out


def test_matches_pure_python_exactly(sample_log: Path) -> None:
    stats = logscope.Stats()
    with open(sample_log, encoding="utf-8", errors="replace", newline="") as f:
        stats.read_from(f)
    expected = normalise(stats.summary(10))
    assert normalise(logscope_rs.analyze_file(str(sample_log), top=10)) == expected


def test_streaming_class(sample_log: Path) -> None:
    s = logscope_rs.LogStats()
    lines = sample_log.read_text().splitlines()
    s.feed_many(lines[:100])
    for line in lines[100:]:
        s.feed(line)
    assert s.lines == len(lines)
    assert normalise(s.summary()) == normalise(logscope_rs.analyze_file(str(sample_log)))
    assert repr(s).startswith("LogStats(lines=")


def test_missing_file_raises_oserror() -> None:
    with pytest.raises(OSError):
        logscope_rs.analyze_file("/definitely/not/here.log")
