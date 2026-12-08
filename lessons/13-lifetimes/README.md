# 13 · Lifetimes

```bash
cargo run -p l13-lifetimes
python3 lessons/13-lifetimes/main.py
```

Lifetimes have a scary reputation. Here's the short version: **a lifetime is the compiler's name for "how long this borrow is valid"**, and most of the time it works them out without you.

## What's actually different

**Python doesn't have this problem, and pays for it.** In Python every object stays alive as long as anything refers to it. The garbage collector tracks that at runtime. It's safe, and it costs memory, CPU, and the occasional pause. Rust has no GC, so it has to prove at compile time that no reference outlives the thing it points at. Lifetimes are that proof.

**You rarely write them.** `fn domain(email: &str) -> Option<&str>` has one input reference, so the output must borrow from it. The compiler fills that in ("lifetime elision"). You only write `'a` when there are several input references and the compiler can't guess which one the output comes from, like `longest`.

**`'a` doesn't change how long anything lives.** It's a label, not an instruction. `longest<'a>` says "the result is valid for as long as *both* inputs are". The compiler then checks every call site against that.

**Structs can borrow.** `Highlight<'a>` holds a `&str` pointing into the original document. No line is copied. In the Python version each `Highlight` holds its own copy of the line. For a 2 GB log file that difference matters a lot, and project 2 relies on it.

**`'static` means "the whole program".** String literals are baked into the binary, so `&'static str` is always valid.

## Where Python would bite you

To be fair: the bug lifetimes prevent, a dangling pointer, mostly can't happen in Python. It's a C and C++ problem (and the source of a big share of security CVEs). The closest Python gets is buffer views:

```python
buf = bytearray(b"hello")
view = memoryview(buf)
buf.extend(b" world")
# BufferError: Existing exports of data: object cannot be re-sized
```

Python catches that at runtime. Here's the classic dangling reference in Rust, returning a borrow of a local variable that's about to be freed:

```rust
fn make_greeting(name: &str) -> &str {
    let greeting = format!("Hello, {name}!");
    &greeting
}
```

```text
error[E0515]: cannot return reference to local variable `greeting`
 --> src/main.rs:3:5
  |
3 |     &greeting
  |     ^^^^^^^^^ returns a reference to data owned by the current function
```

In C this compiles and returns garbage. The fix in Rust is to return the owned `String` instead.

## Try this

1. Change `result = longest(&a, "rust")` to `result = longest(&a, &b)`. Why does the `println!` after the inner block stop compiling, even though `a` is longer than `b`?
2. Change `Highlight` to own a `String`. What else needs to change, and what does it cost?
