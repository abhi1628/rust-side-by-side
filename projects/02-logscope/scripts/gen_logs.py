"""Generate a realistic-looking access log for testing and benchmarks.

    python3 scripts/gen_logs.py --lines 1000000 > bench-data/access.log

The output is deterministic for a given --seed, so Rust and Python can be
compared on exactly the same bytes.
"""

from __future__ import annotations

import argparse
import random
import sys

PATHS = [
    ("/", 30),
    ("/api/products", 22),
    ("/api/cart", 10),
    ("/api/orders", 8),
    ("/login", 6),
    ("/static/app.js", 9),
    ("/static/style.css", 9),
    ("/api/search", 7),
    ("/images/banner.webp", 5),
    ("/checkout", 3),
    ("/admin", 1),
    ("/wp-login.php", 1),
    ("/.env", 1),
]
METHODS = [("GET", 85), ("POST", 12), ("PUT", 2), ("DELETE", 1)]
STATUSES = [(200, 80), (304, 7), (301, 2), (404, 6), (401, 2), (429, 1), (500, 1), (503, 1)]
AGENTS = [
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0 Safari/537.36",
    "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148",
    "Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0",
    "curl/8.5.0",
    "python-requests/2.32.3",
    "Googlebot/2.1 (+http://www.google.com/bot.html)",
]


def weighted(rng: random.Random, items: list[tuple[object, int]]) -> list[object]:
    values, weights = zip(*items, strict=True)
    return rng.choices(values, weights=weights, k=4096)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--lines", type=int, default=100_000)
    ap.add_argument("--seed", type=int, default=42)
    ap.add_argument("--malformed-every", type=int, default=500, help="0 disables junk lines")
    args = ap.parse_args()

    rng = random.Random(args.seed)
    ips = [
        f"{rng.randint(1, 223)}.{rng.randint(0, 255)}.{rng.randint(0, 255)}.{rng.randint(1, 254)}"
        for _ in range(5000)
    ]
    # A handful of very busy clients, like real traffic (and real scrapers).
    hot_ips = ips[:20]
    paths = weighted(rng, PATHS)
    methods = weighted(rng, METHODS)
    statuses = weighted(rng, STATUSES)

    out = sys.stdout
    write = out.write
    for i in range(args.lines):
        if args.malformed_every and i % args.malformed_every == args.malformed_every - 1:
            write("GET /oops this line is not a log line\n")
            continue
        r = rng.random()
        ip = rng.choice(hot_ips) if r < 0.3 else rng.choice(ips)
        hour = min(23, max(0, int(rng.gauss(14, 4))))
        minute, second = rng.randrange(60), rng.randrange(60)
        path = paths[i % 4096]
        if path == "/api/search":
            path = f"{path}?q=item{rng.randrange(1000)}"
        status = statuses[(i * 7) % 4096]
        size = 0 if status == 304 else int(rng.lognormvariate(8, 1.2))
        latency = rng.lognormvariate(-3.5, 1.0) * (8 if status >= 500 else 1)
        write(
            f"{ip} - - [08/Dec/2026:{hour:02d}:{minute:02d}:{second:02d} +0530] "
            f'"{methods[i % 4096]} {path} HTTP/1.1" {status} {size} "-" "{rng.choice(AGENTS)}" {latency:.3f}\n'
        )


if __name__ == "__main__":
    main()
