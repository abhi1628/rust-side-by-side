# 09 · Errors without exceptions

```bash
cargo run -p l09-errors
python3 lessons/09-errors/main.py
```

Both programs parse a tiny `key = value` config file and report what went wrong.

## What's actually different

**Errors are return values.** A Rust function that can fail returns `Result<T, E>`, an enum with two variants: `Ok(value)` or `Err(error)`. There's no hidden second exit path like Python's `raise`. If a function signature doesn't say `Result`, it can't fail (short of a panic, which is for bugs, not for bad input).

**`?` is the whole trick.** `let pairs = parse_pairs(text)?;` means "if this failed, return the error from my function right now, otherwise give me the value". It's as short as letting an exception propagate, except it's visible. You can scan a Rust function and see every line that can fail.

**Errors are typed.** `ConfigError` is an enum, so callers can `match` on exactly what went wrong. Compare with the Python version: every failure is a `ConfigError` with a message string, and to tell them apart you'd need a subclass per case.

**You can't ignore a `Result` by accident.** Calling a function that returns `Result` and not using it gives you a warning (`unused Result that must be used`). Forgetting `try/except` in Python gives you nothing, until it crashes.

**Range checks come free.** Parsing `"80800"` into a `u16` fails because a port can't be bigger than 65535. The Python version needs `max_value` checks by hand.

**`panic!` and `unwrap()` exist, but they're for bugs.** Use them when continuing would mean the program itself is wrong, not when the user typed something odd. You'll see `expect("...")` in examples and tests. Treat it as a TODO in real code.

## Where Python would bite you

```python
raw = "80a"
port = int(raw)  # ValueError: invalid literal for int() with base 10: '80a'
print(f"listening on {port}")
```

Nothing in `int`'s signature tells you it can raise, so nothing reminds you to catch it. In Rust you can't even get the number out without dealing with the failure:

```text
error[E0308]: mismatched types
 --> src/main.rs:3:21
  |
3 |     let port: u16 = raw.parse();
  |               ---   ^^^^^^^^^^^ expected `u16`, found `Result<_, _>`
  |               |
  |               expected due to this
  |
  = note: expected type `u16`
             found enum `Result<_, _>`
```

## Going further

For apps, most people reach for two crates: [`thiserror`](https://docs.rs/thiserror) to derive the `Display`/`Error` boilerplate you see above, and [`anyhow`](https://docs.rs/anyhow) for "I just want to bubble up any error with context". I wrote it by hand here so you can see there's no magic. The projects use plain `std` errors too, to keep the dependency list short.

## Try this

1. Add a `timeout_secs` key that must be between 1 and 300. Add a new `ConfigError` variant for "out of range".
2. Replace one `?` with `.unwrap()` and feed it bad input. Compare the crash message with the nice error.
