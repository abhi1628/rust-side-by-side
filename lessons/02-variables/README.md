# 02 · Variables, mutability and types

```bash
cargo run -p l02-variables
python3 lessons/02-variables/main.py
```

## What's actually different

**Everything is immutable unless you say `mut`.** In Python every name can be rebound and most objects can be changed. In Rust `let x = 5;` is a promise that `x` won't change, and the compiler holds you to it. It feels annoying for a week. Then you start reading other people's code and realise how much easier it is when you can see at a glance which variables move.

**Shadowing is not mutation.** `let level: u8 = level.parse()...` creates a brand new variable that happens to reuse the name. It's the Rust version of `level = int(level)`, and it's the idiomatic way to "convert in place".

**You pick the size of your numbers.** `u8`, `i32`, `i64`, `u64`, `usize`, `f32`, `f64`. Python hides all of this behind one `int` that can grow forever. That's lovely until you're shoving 10 million of them into a list and each one costs 28 bytes. A `Vec<u8>` of 10 million costs 10 MB.

**Overflow is a decision, not an accident.** In debug builds `255_u8 + 1` panics. In release builds it wraps. If you care (and in parsers, money and indices you do), use `checked_add`, `wrapping_add` or `saturating_add` and say what you mean.

**Division rounds differently.** Rust's `/` truncates toward zero (`-7 / 2 == -3`). Python's `//` floors (`-7 // 2 == -4`). This one has bitten every person who's ever ported a Python algorithm to Rust, including me. `div_euclid` gives you Python's behaviour.

**No silent conversions.** `lives * 1.5` works in Python and quietly gives you a float. In Rust you write `f64::from(lives) * 1.5`. More typing, zero mystery.

## Where Python would bite you

Summing numbers you read from a file or `input()`:

```python
total = 0
for line in ["10", "20", "x"]:
    total = total + line  # TypeError: unsupported operand type(s) for +: 'int' and 'str'
print(total)
```

That only blows up when it runs, and if the data is usually clean, it blows up months later. Rust refuses to build it:

```text
error[E0277]: cannot add `&str` to `{integer}`
 --> src/main.rs:4:23
  |
4 |         total = total + line;
  |                       ^ no implementation for `{integer} + &str`
```

The fix forces you to decide what happens with `"x"`. That decision is the actual bug you'd have shipped in Python. Lesson 09 covers how to make it cleanly.

## Try this

1. Uncomment the `score = 20;` line and read the error. Then fix it two different ways.
2. Change `small` to `let small: u8 = 256;`. What does the compiler say?
3. Replace `small.checked_add(1)` with `small + 1`. Rust notices at compile time because `small` is a known constant. Now read the number from `std::env::args()` instead and run it in debug and release builds.
