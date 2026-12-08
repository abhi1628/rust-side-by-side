# Project 4 · searchd

Project 3's search engine, behind a fast async HTTP API, with a tiny search-as-you-type web page. The search code isn't copied or changed: `searchd` depends on the `minisearch` crate as a library, exactly how you'd split a real product into a core library and a service.

```text
$ searchd --index bench-data/rs.json
loaded 5848 docs from bench-data/rs.json
listening on http://127.0.0.1:3000

$ curl -s 'localhost:3000/search?q=thread+pool&limit=2'
{"query":"thread pool","took_ms":0.18,"hits":[
  {"path":"multiprocessing/pool.py","score":15.39,"snippet":"# Module providing the `Pool` class for managing a process pool"},
  {"path":"multiprocessing/dummy/__init__.py","score":14.08,"snippet":"'Event', 'Barrier', 'Queue', 'Manager', 'Pipe', 'Pool', 'JoinableQueue'"}]}
```

Open <http://localhost:3000> in a browser for the web UI.

## API

| Endpoint | Returns |
|---|---|
| `GET /` | the search page |
| `GET /search?q=...&limit=10` | ranked hits with score and a matching line from each file. `limit` is clamped to 1..50 |
| `GET /health` | `{"status": "ok", "docs": ..., "terms": ...}` for load balancers and uptime checks |
| `GET /stats` | request and search counters, uptime |

Errors come back as JSON with a proper status code, e.g. `400 {"error": "missing query parameter q"}`, never as a stack trace.

## Run it

```bash
# 1. build an index with project 3
cargo run --release -p minisearch -- index . -o bench-data/repo.json

# 2. serve it
cargo run --release -p searchd -- --index bench-data/repo.json
cargo run --release -p searchd -- --index bench-data/repo.json --addr 0.0.0.0:8080

# the Python twin (FastAPI + uvicorn), same endpoints, same JSON
pip install -r projects/04-searchd/python/requirements.txt
python3 projects/04-searchd/python/searchd.py --index bench-data/repo.json --port 8000
```

Stop it with Ctrl+C. It finishes in-flight requests before exiting (graceful shutdown).

## What you'll learn

- **axum and Tokio**, the most common way to write web services in Rust today. Routing, query-string extraction into a typed struct, JSON responses, shared state.
- **Shared state across async tasks.** The index is loaded once and shared through an `Arc`. The request counters are atomics, so handlers never wait on a lock (lessons 14 and 15).
- **Not blocking the event loop.** Ranking and reading snippet files is CPU and disk work. `tokio::task::spawn_blocking` moves it off the async worker threads, so one slow search can't stall every other connection. The FastAPI twin does the same thing by declaring the handler with `def` instead of `async def`, which is a detail a surprising number of FastAPI apps get wrong.
- **Typed errors that become HTTP responses.** `ApiError` implements axum's `IntoResponse`, so returning `Err(...)` from a handler produces a JSON error with the right status code.
- **Testing a server without a server.** The tests call the router directly with `tower::ServiceExt::oneshot`. No ports, no sleeps, no flaky network. They run in milliseconds.
- **Graceful shutdown** with `tokio::signal::ctrl_c`.

## Tests

```bash
cargo test -p searchd
python3 -m pytest projects/04-searchd/python
```

## Benchmark

```bash
cargo install oha
bash projects/03-minisearch/bench.sh     # creates bench-data/rs.json
bash projects/04-searchd/bench.sh
```

50 concurrent clients for 10 seconds, searching the ~6,000-file index: **6,510 requests/sec** at 7.7 ms average latency for Rust, **180 requests/sec** at 280 ms for Python, with 80 MiB vs 329 MiB of memory. That gap is partly the language and partly the setup: Uvicorn runs one worker process by default. The benchmarks page explains how to make the comparison fairer, and I'd encourage you to try it.

## On your resume

> Built `searchd`, an async REST search service in Rust (axum, Tokio) over a custom BM25 engine, with shared lock-free state, blocking-work isolation and graceful shutdown; sustained 6,500 req/s at under 8 ms average latency, 36x the throughput of an equivalent FastAPI service.

## Take it further

1. **Hot reload.** Add `POST /reindex` that rebuilds the index in the background and swaps it in atomically. Look at `arc-swap`, or `RwLock<Arc<Index>>`.
2. **Caching.** Keep the last 1,000 query results in an LRU cache. Measure the hit rate on a realistic query mix.
3. **Observability.** Add `tower-http`'s `TraceLayer` and the `tracing` crate for structured request logs, and a `/metrics` endpoint in Prometheus format.
4. **Rate limiting** per client IP.
5. **Dockerfile.** A multi-stage build gives you a container image of a few MB. Compare it with the Python image.
