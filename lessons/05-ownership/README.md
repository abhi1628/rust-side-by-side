# 05 · Ownership

```bash
cargo run -p l05-ownership
python3 lessons/05-ownership/main.py
```

This is the lesson. Everything before it was syntax. Everything after it builds on it.

## The mental model

In Python, a variable is a **name tag** stuck on an object. `b = a` sticks a second tag on the same list. The list lives as long as at least one tag points at it, and a garbage collector cleans up after that.

In Rust, a variable is an **owner**. Every value has exactly one. `let b = a;` *moves* the value: `b` now owns it and `a` is dead. When the owner goes out of scope, the value is freed right there, at the closing brace. No garbage collector, no reference counting (unless you ask for it, lesson 14), no pauses.

Three rules, straight from the Rust book:

1. Each value has one owner.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value is dropped.

## What's actually different

**Moves vs shared references.** `let b = a;` in Rust and `b = a` in Python look identical and do completely different things. Python gives you two names for one object. Rust gives you one name, and the old one stops working.

**`clone()` is explicit.** If you want two independent copies you write `.clone()`. Copies cost memory and time, so Rust makes you put them where people can see them.

**`Copy` types are the exception.** Integers, floats, `bool`, `char` and tuples of them are tiny, so they're copied instead of moved. That's why `let y = x;` with `x = 5` leaves both usable.

**Cleanup is deterministic.** `Drop` runs at the closing brace, in reverse order of creation. Files close, locks release, sockets shut, exactly when you'd expect. Python's `__del__` usually runs promptly in CPython but the language doesn't promise it, which is why Python needs `with` blocks. Run both versions and look at the drop order: Rust drops `second` then `first`, CPython happens to do the opposite here.

## Where Python would bite you

Two names, one list:

```python
default_tags = ["new"]
post_tags = default_tags  # looks like a copy. It isn't.
post_tags.append("rust")
print(default_tags)  # ['new', 'rust']  <- every future post now has "rust"
```

Its famous cousin is the mutable default argument, `def f(tags=[])`, which has been confusing Python programmers since the 90s. In Rust, the line that would cause the bug is the one that won't compile:

```text
error[E0382]: borrow of moved value: `default_tags`
 --> src/main.rs:5:16
  |
2 |     let default_tags = vec![String::from("new")];
  |         ------------ move occurs because `default_tags` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     let mut post_tags = default_tags;
  |                         ------------ value moved here
4 |     post_tags.push(String::from("rust"));
5 |     println!("{default_tags:?}");
  |                ^^^^^^^^^^^^^^ value borrowed here after move
```

Rust gives you two honest options: `.clone()` it (two lists), or borrow it (lesson 06).

## Try this

1. Uncomment both commented-out `println!` lines one at a time and read the errors.
2. Add a third `Noisy` inside the scope, then move it into a variable declared *outside* the scope. When does it drop now?
