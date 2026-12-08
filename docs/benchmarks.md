# Benchmarks

Every project has a `bench.sh` that compares the Rust version with its Python twin. This page collects the results from one run so you know what to expect. **Run them yourself**: numbers on your laptop will be different, and seeing them change is half the fun.

## The machine

- 4-core Intel Xeon @ 2.1 GHz cloud VM, Linux
- Rust 1.97 (release builds, thin LTO), Python 3.13
- hyperfine 2.0, oha for HTTP load
- December 2026

## Results

| Project | What was measured | Rust | Python | Difference |
|---|---|---|---|---|
| 1 · tasks | `tasks list --all` with 5,000 tasks | 10.8 ms | 89.7 ms | 8.3x faster |
| 1 · tasks | `tasks list` on an empty file (startup cost) | 1.5 ms | 55.4 ms | 37x faster |
| 2 · logscope | 1,000,000-line, 149 MB access log | 0.60 s | 4.79 s | 8.0x faster |
| 2 · logscope | peak memory, same file | 3.4 MiB | 18.0 MiB | 5.3x less |
| 3 · minisearch | index 5,845 files from the Python install, 1 worker | 1.52 s | 9.35 s | 6.2x faster |
| 3 · minisearch | same, 4 workers (threads vs processes) | 0.79 s | 7.37 s | 9.3x faster |
| 3 · minisearch | peak memory while indexing, 4 workers | 124 MiB | 561 MiB | 4.5x less |
| 3 · minisearch | one search, including loading the index | 0.32 s | 0.86 s | 2.7x faster |
| 4 · searchd | search requests/sec, 50 concurrent clients, 10 s | 6,510 | 180 | 36x more |
| 4 · searchd | average latency under that load | 7.7 ms | 280 ms | 36x lower |
| 4 · searchd | server memory after the test | 80 MiB | 329 MiB | 4.1x less |
| 5 · logscope-py | analyse the 149 MB log *from inside Python* | 0.47 s | 4.20 s | 9.0x faster |

## Reading these honestly

A few things worth noticing, because they're more interesting than "Rust fast":

**Startup time dominates small programs.** For project 1, most of Python's 55 ms is starting the interpreter and importing modules. For a CLI you run fifty times a day, that's the difference between "instant" and "slight lag". For a script you run once, nobody cares.

**8x is a typical gap for plain, single-threaded code**, not 100x. Both versions of logscope use the same algorithm and neither is heroically optimised. Python's string methods are implemented in C, so when you mostly call those, Python holds up well. The gap grows when the work is in Python-level loops and objects.

**Parallelism is where it gets lopsided.** Rust's indexer goes from 1.52 s to 0.79 s with 4 threads. Python's goes from 9.35 s to 7.37 s with 4 processes, because each worker's results have to be pickled and copied back to the parent, and the merge and JSON writing are single-threaded in both. (Rust doesn't get a perfect 4x either. That's Amdahl's law: the merge step doesn't parallelise. Project 3's README suggests how to fix it.)

**Servers multiply everything.** searchd is CPU-bound per request (ranking plus reading snippet files) and has to juggle 50 connections. Tokio spreads that over all four cores. Uvicorn runs one worker process by default, so in this setup Python is using one core. Running Uvicorn with `--workers 4` would narrow the gap a lot, at the price of four copies of the index in memory. The load generator (oha) also runs on the same four cores, which hurts both sides.

**Memory is the quiet win.** Every Python object carries a header, every int is an object, every dict entry is a few pointers. Rust stores a `u32` in four bytes. For services that run all day, the memory column often matters more than the speed column.

**Project 5 is the punchline.** The 9x from the Rust extension comes from the same code as project 2's CLI, called from a normal Python script with a normal `import`. Your users don't need to know Rust is there.

## Reproducing

From the repo root:

```bash
bash projects/01-tasks/bench.sh
bash projects/02-logscope/bench.sh        # generates bench-data/access.log first
bash projects/03-minisearch/bench.sh      # indexes your Python stdlib; pass a folder to index something else
bash projects/04-searchd/bench.sh         # needs bench-data/rs.json from the step above, and oha
cd projects/05-logscope-py && maturin develop --release && python3 bench.py ../../bench-data/access.log
```

The generated data goes into `bench-data/`, which is git-ignored.
