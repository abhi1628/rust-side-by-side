# 16 · Async with Tokio

```bash
cargo run -p l16-async
python3 lessons/16-async/main.py
```

This is the first lesson with a dependency: [Tokio](https://tokio.rs), the async runtime most of the Rust ecosystem is built on. Cargo downloads it on first build.

## What's actually different

**Same idea, same keywords.** `async fn` and `.await` in Rust map almost one to one onto `async def` and `await` in Python. `JoinSet` is `TaskGroup`, `timeout` is `wait_for`, `select!` is `asyncio.wait(..., FIRST_COMPLETED)` without the cleanup boilerplate. If you know asyncio you already know the shape of this.

**The runtime is a library, not part of the language.** Python ships asyncio in the standard library. Rust ships the `async` syntax and lets crates provide the event loop. Tokio is the de facto standard, and it's multi-threaded by default: tasks are spread over all your cores. An asyncio event loop runs on one thread.

**Async is for waiting, threads are for computing.** Same rule as Python. Async lets one thread juggle thousands of network connections. It doesn't make maths faster. Put CPU-heavy work in `tokio::task::spawn_blocking` or on a thread pool, or it'll stall every other task on that thread. Python has the same trap with `asyncio.to_thread`.

**`.await` is postfix.** `fetch(url).await.status` chains nicely, which is why Rust didn't copy Python's prefix `await`.

**Futures do nothing until awaited.** Both languages agree here. Calling `fetch(url)` just builds a value describing the work.

## Where Python would bite you

Forgetting `await`:

```python
async def run():
    resp = fetch("https://example.com")  # forgot await
    if resp.status == 200:
        print("ok")


# AttributeError: 'coroutine' object has no attribute 'status'
# RuntimeWarning: coroutine 'fetch' was never awaited
```

Worse, if you never touch `resp`, Python just prints the warning and the request silently never happens. In Rust a future and its result are different types, so the missing `.await` is caught immediately:

```text
error[E0609]: no field `status` on type `impl Future<Output = Response>`
 --> src/main.rs:5:13
  |
5 |     if resp.status == 200 {
  |             ^^^^^^ field not available in `impl Future`, but it is available in its `Output`
  |
help: consider `await`ing on the `Future` to access the field
  |
5 |     if resp.await.status == 200 {
  |            ++++++
```

## Try this

1. Spawn 10,000 `fetch` calls with 100 ms each. How long does it take? How much memory? (Each Tokio task is a few hundred bytes.)
2. Put a CPU-heavy loop (count primes, lesson 15) inside one task without `spawn_blocking`. What happens to the timing of the others?
