"""logscope: the Python twin of the Rust CLI. Same parser, same output.

python3 logscope.py access.log
cat access.log | python3 logscope.py --json
"""

from __future__ import annotations

import argparse
import json
import math
import sys
from collections import Counter
from collections.abc import Iterable
from dataclasses import dataclass, field
from typing import IO, NamedTuple

MAX_TRACKED_MS = 10_000


class Entry(NamedTuple):
    ip: str
    hour: int
    method: str
    path: str
    status: int
    bytes: int
    latency_ms: int | None


def _delimited(s: str, open_: str, close: str) -> tuple[str, str] | None:
    if not s.startswith(open_):
        return None
    end = s.find(close, 1)
    if end == -1:
        return None
    return s[1:end], s[end + 1 :].lstrip()


def parse_line(line: str) -> Entry | None:
    """Parse one combined-format line, or return None. Mirrors parse.rs."""
    fields = line.split(" ", 3)
    if len(fields) < 4 or not fields[0]:
        return None
    ip, _ident, _user, rest = fields

    d = _delimited(rest, "[", "]")
    if d is None:
        return None
    time, rest = d
    colon = time.find(":")
    hour_text = time[colon + 1 : colon + 3]
    if colon == -1 or len(hour_text) != 2 or not hour_text.isdigit() or int(hour_text) >= 24:
        return None
    hour = int(hour_text)

    d = _delimited(rest, '"', '"')
    if d is None:
        return None
    request, rest = d
    parts = request.split(" ")
    if len(parts) < 2 or not parts[0]:
        return None
    method, target = parts[0], parts[1]
    path = target.split("?", 1)[0]

    nums = rest.split(" ", 2)
    if len(nums) < 2 or not nums[0].isdigit():
        return None
    status = int(nums[0])
    if not 100 <= status < 600:
        return None
    if nums[1] == "-":
        size = 0
    elif nums[1].isdigit():
        size = int(nums[1])
    else:
        return None

    latency_ms = None
    tail = nums[2] if len(nums) > 2 else ""
    ref = _delimited(tail, '"', '"')
    ua = _delimited(ref[1], '"', '"') if ref else None
    if ua and ua[1]:
        try:
            secs = float(ua[1].split()[0])
            if math.isfinite(secs) and secs >= 0:
                latency_ms = math.floor(secs * 1000 + 0.5)  # round half up, like Rust's f64::round
        except ValueError:
            pass

    return Entry(ip, hour, method, path, status, size, latency_ms)


@dataclass
class Stats:
    lines: int = 0
    malformed: int = 0
    bytes: int = 0
    status: list[int] = field(default_factory=lambda: [0] * 6)
    by_hour: list[int] = field(default_factory=lambda: [0] * 24)
    paths: Counter[str] = field(default_factory=Counter)
    ips: Counter[str] = field(default_factory=Counter)
    latency_hist: list[int] = field(default_factory=lambda: [0] * (MAX_TRACKED_MS + 1))
    latency_count: int = 0
    latency_max: int = 0

    def feed(self, line: str) -> None:
        self.lines += 1
        e = parse_line(line)
        if e is None:
            self.malformed += 1
            return
        self.bytes += e.bytes
        self.status[e.status // 100] += 1
        self.by_hour[e.hour] += 1
        self.paths[e.path] += 1
        self.ips[e.ip] += 1
        if e.latency_ms is not None:
            self.latency_hist[min(e.latency_ms, MAX_TRACKED_MS)] += 1
            self.latency_count += 1
            self.latency_max = max(self.latency_max, e.latency_ms)

    def read_from(self, stream: Iterable[str]) -> None:
        for line in stream:
            self.feed(line.rstrip("\r\n"))

    def percentile(self, p: float) -> int | None:
        if self.latency_count == 0:
            return None
        rank = max(1, math.ceil(p / 100 * self.latency_count))
        seen = 0
        for ms, count in enumerate(self.latency_hist):
            seen += count
            if seen >= rank:
                return ms
        return self.latency_max

    def summary(self, top: int) -> dict[str, object]:
        def top_n(c: Counter[str]) -> list[tuple[str, int]]:
            return sorted(c.items(), key=lambda kv: (-kv[1], kv[0]))[:top]

        busiest = max(range(24), key=lambda h: (self.by_hour[h], -h))
        s = self.status
        return {
            "lines": self.lines,
            "parsed": self.lines - self.malformed,
            "malformed": self.malformed,
            "bytes": self.bytes,
            "status": {
                "info": s[1],
                "success": s[2],
                "redirect": s[3],
                "client_error": s[4],
                "server_error": s[5],
            },
            "top_paths": top_n(self.paths),
            "top_ips": top_n(self.ips),
            "unique_ips": len(self.ips),
            "latency": None
            if self.latency_count == 0
            else {
                "p50": self.percentile(50),
                "p95": self.percentile(95),
                "p99": self.percentile(99),
                "max": self.latency_max,
            },
            "busiest_hour": [busiest, self.by_hour[busiest]] if self.by_hour[busiest] else None,
        }


def human_bytes(n: int) -> str:
    units = ["B", "KiB", "MiB", "GiB", "TiB"]
    value, unit = float(n), 0
    while value >= 1024 and unit < len(units) - 1:
        value /= 1024
        unit += 1
    return f"{n} B" if unit == 0 else f"{value:.1f} {units[unit]}"


def render(s: dict) -> str:
    out = [
        f"{s['lines']:,} lines, {s['parsed']:,} parsed, {s['malformed']:,} malformed",
        f"{human_bytes(s['bytes'])} served to {s['unique_ips']:,} unique clients",
        "",
        "status",
    ]
    st = s["status"]
    for label, key in [
        ("1xx", "info"),
        ("2xx", "success"),
        ("3xx", "redirect"),
        ("4xx", "client_error"),
        ("5xx", "server_error"),
    ]:
        n = st[key]
        if n:
            pct = n * 100 / s["parsed"] if s["parsed"] else 0.0
            out.append(f"  {label}  {n:>12,}  {pct:>5.1f}%")
    for title, rows in [("top paths", s["top_paths"]), ("top clients", s["top_ips"])]:
        if rows:
            out += ["", title] + [f"  {n:>12,}  {key}" for key, n in rows]
    out.append("")
    if (lat := s["latency"]) is not None:
        out.append(
            f"latency   p50 {lat['p50']} ms   p95 {lat['p95']} ms   "
            f"p99 {lat['p99']} ms   max {lat['max']:,} ms"
        )
    if (busy := s["busiest_hour"]) is not None:
        hour, n = busy
        out.append(f"busiest   {hour:02d}:00-{(hour + 1) % 24:02d}:00 with {n:,} requests")
    return "\n".join(out) + "\n"


def open_text(path: str) -> IO[str]:
    if path == "-":
        return sys.stdin
    return open(path, encoding="utf-8", errors="replace", newline="")


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="logscope", description="Summarise web server access logs.")
    ap.add_argument("files", nargs="*", default=["-"])
    ap.add_argument("-n", "--top", type=int, default=5)
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args(argv)

    stats = Stats()
    try:
        for path in args.files:
            with open_text(path) as f:
                stats.read_from(f)
    except OSError as e:
        print(f"error: {e}", file=sys.stderr)
        return 1

    summary = stats.summary(args.top)
    if args.json:
        print(json.dumps(summary, indent=2))
    else:
        sys.stdout.write(render(summary))
    return 0


if __name__ == "__main__":
    sys.exit(main())
