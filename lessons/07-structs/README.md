# 07 · Structs and methods

```bash
cargo run -p l07-structs
python3 lessons/07-structs/main.py
```

## What's actually different

**Data and behaviour are declared separately.** A `struct` lists the fields. An `impl` block adds methods. You can have several `impl` blocks, even in different files. In Python both live inside `class`.

**`self` comes in three flavours.** `&self` reads, `&mut self` writes, and plain `self` consumes the value (the method takes ownership, so the struct can't be used afterwards). The signature tells you what a method does to your object before you read its body.

**No inheritance.** Rust has no `class Savings(Account)`. You share behaviour with traits (lesson 11) and reuse data by putting one struct inside another. Most experienced Python developers I know already prefer composition, so this hurts less than it sounds.

**No constructors, just functions.** `Account::new(...)` is an ordinary function that happens to return `Self`. You can have `new`, `with_balance`, `from_csv_row`... whatever reads best.

**`#[derive(...)]` is `@dataclass`.** `Debug` gives you a `repr`, `Clone` gives you `deepcopy`, `PartialEq` gives you `==`. You opt in to each one. Notice that `Account` can't be copied by accident because it doesn't derive `Copy`.

**Fields are fixed.** You can't attach a new attribute to a struct at runtime. Python lets you, which leads straight to...

## Where Python would bite you

A typo when setting an attribute:

```python
acct = Account("Asha", balance_paise=100)
acct.balence_paise = 0  # typo: creates a brand new attribute
print(acct.balance_paise)  # 100. The reset silently didn't happen.
```

Python happily invents `balence_paise`. (`__slots__` would catch it, but almost nobody uses it.) Rust structs have a fixed shape:

```text
error[E0609]: no field `balence` on type `Account`
 --> src/main.rs:4:10
  |
4 |     acct.balence = 0; // reset at month end
  |          ^^^^^^^ unknown field
  |
help: a field with a similar name exists
  |
4 -     acct.balence = 0; // reset at month end
4 +     acct.balance = 0; // reset at month end
```

## Try this

1. Add a `fn close(self) -> i64` method that returns the final balance. Try to use `acct` after calling it.
2. Why do both versions store money in paise (integers) instead of rupees as floats? Try `0.1 + 0.2` in either language.
