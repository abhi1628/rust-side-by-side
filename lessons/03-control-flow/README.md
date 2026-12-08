# 03 · Control flow

```bash
cargo run -p l03-control-flow
python3 lessons/03-control-flow/main.py
```

## What's actually different

**Almost everything is an expression.** `if`, `match`, `loop` and plain `{ blocks }` all produce values. That's why Rust has no `x if cond else y` ternary: `if cond { x } else { y }` already is one.

**`match` has to be exhaustive.** Python 3.10 added `match`, and it looks similar, but if no case matches Python just carries on. Rust won't compile a `match` that forgets a possibility. That rule sounds small. It's the reason Rust programs refactor so well, which you'll see in lesson 08.

**`loop` can return a value.** `let x = loop { ... break value; };` replaces the "set a variable then break" dance.

**Labeled breaks.** `break 'outer;` jumps out of nested loops. In Python you'd use a flag, an exception, or move the loops into a function and `return`.

**Ranges.** `1..=15` includes 15, `1..15` doesn't. Python's `range(1, 16)` is the same as `1..16`.

## Where Python would bite you

You add a new status to your app and forget one of the places that handles statuses.

```python
def label(status):
    match status:
        case "active":
            return "active"
        case "suspended":
            return "suspended"


print(label("deleted"))  # prints None. No error, no warning.
```

That `None` will travel a long way before something crashes, and the crash will be nowhere near this function. In Rust, adding `Deleted` to the enum breaks the build at every `match` that doesn't handle it:

```text
error[E0004]: non-exhaustive patterns: `Status::Deleted` not covered
 --> src/main.rs:4:11
  |
4 |     match s {
  |           ^ pattern `Status::Deleted` not covered
```

The compiler gives you a to-do list of every place you need to update.

## Try this

1. Remove the `_ => '?'` arm in `grade`. Why does Rust complain even though every *sensible* score is covered?
2. Rewrite the FizzBuzz `match` in Python using `if/elif`. Which version do you find easier to read?
