# 01 · Hello, and what Cargo does for you

```bash
cargo run -p l01-hello -- Ada
python3 lessons/01-hello/main.py Ada
```

Both print the same three lines. The interesting part is everything that happens *before* the Rust one prints anything.

## What's actually different

**Python runs your file. Rust builds a program first.** `python3 main.py` reads the source and starts executing line one. `cargo run` compiles the whole crate into a native binary, and only if that succeeds does it run it. You'll find the binary in `target/debug/l01-hello`. Copy it to another Linux machine and it runs with no Rust installed. Try that with a `.py` file.

**Cargo is pip + venv + pytest + black + a build system.** One tool. `cargo new`, `cargo add`, `cargo test`, `cargo fmt`, `cargo clippy`, `cargo doc`. Python is finally getting something similar with `uv`, which (fun fact) is written in Rust.

**`println!` is a macro.** The `!` means it runs at compile time. That's why `println!("{nmae}")` is a compile error and not a runtime surprise.

**`len()` means different things.** Python's `len("héllo")` is 5 characters. Rust's `"héllo".len()` is 6 *bytes*, because Rust strings are UTF-8 and it won't pretend that indexing by character is cheap. I used `len(name.encode())` in the Python file so both print the same number.

## Where Python would bite you

A typo in a variable name inside a branch you rarely hit:

```python
def greet(name, shout=False):
    if shout:
        print(f"HELLO {nmae.upper()}")  # typo
    print(f"Hello {name}")


greet("Ada")  # works fine
greet("Ada", shout=True)  # NameError: name 'nmae' is not defined
```

Python is happy until the day that branch runs, usually in production. The same typo in Rust:

```rust
fn greet(name: &str, shout: bool) {
    if shout {
        println!("HELLO {}", nmae.to_uppercase());
    }
    println!("Hello {name}");
}
```

```text
error[E0425]: cannot find value `nmae` in this scope
 --> src/main.rs:3:30
  |
3 |         println!("HELLO {}", nmae.to_uppercase());
  |                              ^^^^ help: a local variable with a similar name exists: `name`
```

It doesn't build. And look at that `help:` line. Rust's compiler errors are famously good. Read them all the way through, they usually tell you the fix.

## Try this

1. Run `cargo build --release` and compare the size and speed of `target/release/l01-hello` with `target/debug/l01-hello`.
2. Pass a name with an emoji in it. Do the byte counts still match between the two versions?
