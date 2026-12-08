# 15 · Threads and "fearless concurrency"

```bash
cargo run --release -p l15-threads
python3 lessons/15-threads/main.py
```

Use `--release` for this one. Timing debug builds is meaningless.

## What's actually different

**Rust threads run in parallel. Python threads (mostly) don't.** Standard CPython has the Global Interpreter Lock: only one thread runs Python bytecode at a time. Threads help when you're waiting on the network or disk, not when you're crunching numbers. Run both files and compare: the Rust version speeds up with every core, the Python thread pool barely moves, and you need a *process* pool (separate interpreters, pickled data) to get real parallelism.

Python 3.13 added an experimental free-threaded build without the GIL, and 3.14 made it officially supported (still opt-in). It's a big deal, and it means Python programmers are about to meet the bugs Rust has been preventing for a decade.

**Data races are compile errors.** Rust's type system knows which types are safe to send to another thread (`Send`) and safe to share between threads (`Sync`). `Rc` isn't `Send`, so you can't accidentally share it across threads. `Arc` is. A plain `&mut i32` can't be held by two threads at once. This is the same borrow rule from lesson 06, and it turns out to be exactly the rule that rules out data races. That's what people mean by "fearless concurrency".

**Three tools, pick by shape of problem.**

- **`thread::scope`** for "split the work, wait for all of it". Threads can borrow local data because the scope guarantees they finish first.
- **`Arc<Mutex<T>>`** or atomics for shared state. The `Mutex` *owns* the data, so you physically can't touch it without locking. In Python the lock and the data are two separate objects and nothing connects them.
- **Channels (`mpsc`)** to send results to one place. Often the cleanest: no shared state at all.

**For real projects, look at `rayon`.** Change `.iter()` to `.par_iter()` and you're parallel. Project 3 uses plain `std` threads so you can see how it works underneath.

## Where Python would bite you

Remove the `with lock:` from the Python `bump` function:

```python
hits = 0


def bump():
    global hits
    for _ in range(10_000):
        hits += 1  # read, add, write: three steps, not one
```

`hits += 1` isn't atomic. Depending on your Python version and luck, you'll get 40000 most of the time and a smaller number some of the time. On the free-threaded build you'll get the wrong number often. That's the worst kind of bug: it passes your tests.

The Rust equivalent doesn't compile:

```text
error[E0499]: cannot borrow `hits` as mutable more than once at a time
  --> src/main.rs:6:21
   |
4  |       thread::scope(|s| {
   |                      - has type `&'1 Scope<'1, '_>`
5  |           for _ in 0..4 {
6  |               s.spawn(|| {
   |               -       ^^ `hits` was mutably borrowed here in the previous iteration of the loop
```

You're forced to pick: a `Mutex`, an atomic, or channels.

## Try this

1. Set `workers` to 1, 2, 4 and 8 and plot the times. Where does it stop improving, and why?
2. Replace the atomic with `Arc<Mutex<usize>>`. Time 4 threads × 1,000,000 increments with each. Which is faster, and by how much?
