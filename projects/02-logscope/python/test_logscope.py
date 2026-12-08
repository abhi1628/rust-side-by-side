"""Run with: python3 -m pytest projects/02-logscope/python"""

from __future__ import annotations

import io

from logscope import Stats, parse_line, render

LINE = '203.0.113.9 - - [08/Dec/2026:14:03:11 +0530] "GET /api/orders?page=2 HTTP/1.1" 200 1532 "-" "curl/8.5" 0.042'


def line(ip: str, path: str, status: int, latency: str) -> str:
    return f'{ip} - - [08/Dec/2026:10:00:00 +0530] "GET {path} HTTP/1.1" {status} 100 "-" "t" {latency}'


def test_parses_a_full_line() -> None:
    e = parse_line(LINE)
    assert e is not None
    assert (e.ip, e.hour, e.method, e.path, e.status, e.bytes, e.latency_ms) == (
        "203.0.113.9",
        14,
        "GET",
        "/api/orders",
        200,
        1532,
        42,
    )


def test_latency_optional_and_dash_bytes() -> None:
    e = parse_line(
        '10.0.0.1 - alice [01/Jan/2026:00:59:59 +0000] "POST /login HTTP/2.0" 302 - "https://x.test/" "Mozilla/5.0 (X11; Linux)"'
    )
    assert e is not None
    assert (e.hour, e.status, e.bytes, e.latency_ms, e.path) == (0, 302, 0, None, "/login")


def test_rejects_garbage() -> None:
    for bad in [
        "",
        "hello world",
        '1.2.3.4 - - [bad time] "GET / HTTP/1.1" 200 1 "-" "-"',
        '1.2.3.4 - - [08/Dec/2026:25:00:00 +0530] "GET / HTTP/1.1" 200 1 "-" "-"',
        '1.2.3.4 - - [08/Dec/2026:10:00:00 +0530] "GET / HTTP/1.1" 999 1 "-" "-"',
        '1.2.3.4 - - [08/Dec/2026:10:00:00 +0530] "GET / HTTP/1.1" 200 lots "-" "-"',
        '1.2.3.4 - - [08/Dec/2026:10:00:00 +0530] "" 200 1 "-" "-"',
    ]:
        assert parse_line(bad) is None, bad


def test_counts_and_tops() -> None:
    log = "\n".join(
        [
            line("1.1.1.1", "/a", 200, "0.010"),
            line("1.1.1.1", "/a?x=1", 200, "0.020"),
            line("2.2.2.2", "/b", 404, "0.030"),
            "garbage",
            line("3.3.3.3", "/a", 503, "0.040"),
        ]
    )
    stats = Stats()
    stats.read_from(io.StringIO(log))
    s = stats.summary(2)
    assert (s["lines"], s["parsed"], s["malformed"]) == (5, 4, 1)
    assert s["top_paths"] == [("/a", 3), ("/b", 1)]
    assert s["busiest_hour"] == [10, 4]
    assert "5xx" in render(s)


def test_percentiles_use_nearest_rank() -> None:
    stats = Stats()
    for ms in range(1, 101):
        stats.feed(line("1.1.1.1", "/", 200, f"{ms / 1000:.3f}"))
    assert [stats.percentile(p) for p in (50, 95, 99, 100)] == [50, 95, 99, 100]
