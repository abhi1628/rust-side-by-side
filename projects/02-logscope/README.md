# Project 2 · logscope

Point it at a web server access log, any size, and it tells you what happened: traffic by status code, the busiest endpoints, your heaviest clients, latency percentiles and the peak hour. It reads the file line by line, so a 20 GB log uses the same few megabytes of memory as a 20 KB one.

```text
$ logscope bench-data/access.log
1,000,000 lines, 998,000 parsed, 2,000 malformed
5.3 GiB served to 5,000 unique clients

status
  2xx       810,618   81.2%
  3xx        84,319    8.4%
  4xx        86,251    8.6%
  5xx        16,812    1.7%

top paths
       274,321  /
       203,216  /api/products
        79,936  /static/style.css
        76,733  /api/orders
        75,796  /static/app.js

top clients
        15,481  89.135.22.187
        15,257  117.186.83.95
        15,243  60.51.194.72
        15,229  142.150.185.148
        15,213  118.63.193.21

latency   p50 31 ms   p95 174 ms   p99 401 ms   max 15,924 ms
busiest   13:00-14:00 with 98,824 requests
```

It understands the **combined** log format, which is Nginx's default and common on Apache, plus an optional request time at the end of the line (Nginx's `$request_time`).

## Run it

```bash
# make a realistic 1M-line test log (about 150 MB)
mkdir -p bench-data
python3 projects/02-logscope/scripts/gen_logs.py --lines 1000000 > bench-data/access.log

cargo run --release -p logscope -- bench-data/access.log
cargo run --release -p logscope -- --top 10 --json bench-data/access.log
cat bench-data/access.log | cargo run --release -p logscope       # stdin works too

python3 projects/02-logscope/python/logscope.py bench-data/access.log
```

Both versions produce byte-for-byte identical output, text and JSON. I checked that on the full 1M-line file; try `diff` yourself.

If you have a real server, run it on `/var/log/nginx/access.log`. That's when it gets fun.

## What's in here

```
src/
├── parse.rs    parse one line into an Entry, without allocating
├── stats.rs    streaming aggregation, latency histogram, percentiles
├── report.rs   the human-readable output
├── lib.rs      the library API (project 5 reuses it)
└── main.rs     CLI
scripts/
└── gen_logs.py deterministic fake traffic for tests and benchmarks
python/
├── logscope.py
└── test_logscope.py
```

## What you'll learn

- **Zero-copy parsing with lifetimes.** `Entry<'a>` holds `&str` slices pointing into the original line. Parsing a line allocates nothing. This is lesson 13 doing real work, and it's the main reason the Rust version is fast.
- **Streaming I/O.** `read_until` into one reused buffer, instead of reading the whole file or allocating a new `String` per line. Memory stays flat no matter the file size.
- **Being robust to bad data.** Real logs contain garbage: truncated lines, bots sending binary, invalid UTF-8. Malformed lines are counted and skipped, never fatal. `String::from_utf8_lossy` handles bad bytes without aborting.
- **Percentiles without storing every value.** A fixed histogram of 1 ms buckets gives exact p50/p95/p99 for anything under 10 seconds in 80 KB of memory. Sorting a million latencies would need 4 MB and a sort.
- **Avoiding allocations in hot loops.** The `bump()` helper only allocates a `String` key the first time it sees a path. `HashMap::entry()` would allocate on every single line.
- **Library + binary in one crate.** `lib.rs` exposes `parse_line`, `Stats` and `analyze`, so project 5 can wrap the exact same code for Python.

## Tests

```bash
cargo test -p logscope
python3 -m pytest projects/02-logscope/python
```

The tests include the ugly cases: missing latency, `-` for bytes, user agents full of spaces and parentheses, hour 25, status 999, `NaN` as a latency, and invalid UTF-8.

## Benchmark

```bash
bash projects/02-logscope/bench.sh
```

On a 1M-line, 149 MB log: **0.60 s** for Rust, **4.79 s** for Python (8x), using 3.4 MiB vs 18 MiB of memory. Same algorithm on both sides. See [docs/benchmarks.md](../../docs/benchmarks.md) for why 8x is the honest number and not 100x.

## On your resume

> Developed `logscope`, a streaming web-server log analyzer in Rust that processes 1M+ lines per second in constant memory using zero-copy parsing and histogram-based latency percentiles (p50/p95/p99); 8x faster with 5x less memory than an equivalent Python tool.

## Take it further

1. **Gzip support.** Logs get rotated into `.gz` files. Add the `flate2` crate and detect the extension.
2. **Parallel parsing.** Split the file into byte ranges (snapping to newlines), analyse each on a thread, and merge the `Stats`. You'll need a `Stats::merge` method. Project 3 shows the threading pattern.
3. **`--since` and `--until`** filters on the timestamp. You'll have to parse the full date, not just the hour.
4. **Follow mode** (`logscope -f`), like `tail -f`, updating the report every few seconds.
5. **Slowest endpoints**: average and p95 latency per path, not just overall.
