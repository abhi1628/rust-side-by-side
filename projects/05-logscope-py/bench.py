"""Pure Python vs the Rust extension, on the same file, in the same process.

maturin develop --release
python3 bench.py ../../bench-data/access.log
"""

from __future__ import annotations

import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "02-logscope" / "python"))
import logscope  # noqa: E402
import logscope_rs  # noqa: E402


def timed(label: str, fn):
    start = time.perf_counter()
    result = fn()
    elapsed = time.perf_counter() - start
    print(f"{label:<28} {elapsed:8.3f} s")
    return result, elapsed


def pure_python(path: str) -> dict:
    stats = logscope.Stats()
    with open(path, encoding="utf-8", errors="replace", newline="") as f:
        stats.read_from(f)
    return stats.summary(5)


def main() -> None:
    path = sys.argv[1] if len(sys.argv) > 1 else "access.log"
    print(f"file: {path} ({Path(path).stat().st_size / 1e6:.0f} MB)\n")
    py, py_time = timed("pure Python", lambda: pure_python(path))
    rs, rs_time = timed("logscope_rs.analyze_file", lambda: logscope_rs.analyze_file(path))
    same = py["lines"] == rs["lines"] and py["latency"] == rs["latency"]
    print(f"\n{py_time / rs_time:.1f}x faster, same answer: {same}")


if __name__ == "__main__":
    main()
