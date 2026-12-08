# 08 · Enums and Option

```bash
cargo run -p l08-enums-and-option
python3 lessons/08-enums-and-option/main.py
```

If ownership is the hardest part of Rust, enums are the part people miss most when they go back to other languages.

## What's actually different

**Enums carry data.** Python's `Enum` is a list of named constants. A Rust enum is a list of *shapes*: `Cash` holds nothing, `Upi` holds a string, `Card` holds a number and a network. To do the same in Python I needed three dataclasses and a union type. In type-theory terms this is a "sum type", and it's the single most useful thing Rust borrowed from functional languages.

**`match` checks you covered every shape.** Look at `fee_percent` in the Python file. It ends with `raise AssertionError("unreachable")` because Python can't prove the `match` is complete. Rust can, so the Rust version needs no fallback. Add a `Payment::Wallet` variant and the compiler lists every `match` you have to update.

**There is no `None` (or `null`).** A value is either there or the type says it might not be: `Option<User>`. `Option` is just an enum with two variants, `Some(value)` and `None`. You can't reach the value inside without dealing with the `None` case first.

Tony Hoare, who invented null references in 1965, later called them his "billion-dollar mistake". Rust is one of the languages that took him seriously.

**Handy Option methods.** `unwrap_or`, `map`, `map_or`, `and_then`, `as_deref`, `?` (lesson 09). Most real code uses these instead of full `match` blocks.

## Where Python would bite you

The most common runtime error in Python codebases, by a wide margin:

```python
user = find_user(users, 3)
print(f"Welcome back, {user.name}")
# AttributeError: 'NoneType' object has no attribute 'name'
```

`find_user` returns `User | None`. The type hint is right there, but nothing makes you check it. Rust:

```text
error[E0609]: no field `name` on type `Option<&User>`
 --> src/main.rs:8:39
  |
8 |     println!("Welcome back, {}", user.name);
  |                                       ^^^^ unknown field
  |
help: one of the expressions' fields has a field of the same name
  |
8 |     println!("Welcome back, {}", user.unwrap().name);
  |                                       +++++++++
```

The compiler even suggests `unwrap()`. Don't take that suggestion in real code: `unwrap()` just turns the compile error back into a crash. Use `match`, `if let`, or `map_or`.

## Try this

1. Add a `Payment::Wallet { provider: String }` variant. Count how many places the compiler sends you to.
2. Change `email` to a plain `String` and represent "no email" as `""`. What did you lose?
