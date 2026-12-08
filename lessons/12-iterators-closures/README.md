# 12 · Iterators and closures

```bash
cargo run -p l12-iterators-closures
python3 lessons/12-iterators-closures/main.py
```

If you like list comprehensions and generators, you'll like this lesson. Iterator chains are where Rust starts to feel expressive.

## What's actually different

**Iterator chains instead of comprehensions.** `[s.name for s in students if s.marks >= 60]` becomes `students.iter().filter(|s| s.marks >= 60).map(|s| s.name).collect()`. Longer to type, but it reads top to bottom, and it keeps going: `.take(3)`, `.windows(2)`, `.zip(...)`, `.rev()`, `.chunks(10)`, `.flat_map(...)`.

**Every iterator is lazy, like a generator.** Nothing happens until something consumes it (`collect`, `sum`, `count`, `for`). That's why `(1..)` (an infinite range) is fine as long as you `take` from it.

**They compile down to plain loops.** This surprises people. A chain of `filter().map().sum()` produces the same machine code as a hand-written `for` loop with an `if`, and sometimes better, because the compiler can drop bounds checks. Rust calls this a "zero-cost abstraction". In Python a generator expression is noticeably slower than a list comprehension because each step is a function call on a frame object.

**`collect()` needs to know what to build.** `Vec<_>`, `HashMap<_, _>`, `String`, `HashSet<_>`... the same `collect()` builds whichever one you ask for.

**Closures borrow what they capture.** `|s| s.marks >= cutoff` borrows `cutoff`. A closure that changes captured state has to be declared `mut`, which mirrors `nonlocal` in Python. Add `move` in front (`move |x| ...`) when the closure must own its captures, e.g. when you send it to another thread (lesson 15).

**`.iter()` vs `.into_iter()` vs `.iter_mut()`.** Borrow each item, take ownership of each item, or borrow each item mutably. It's lessons 05 and 06 again, applied to loops.

## Where Python would bite you

Reusing a generator:

```python
marks = [91, 58, 76, 84, 39]
passing = (m for m in marks if m >= 60)
total = sum(passing)
count = len(list(passing))  # 0. The generator was already used up.
print(total / count)  # ZeroDivisionError
```

If you'd used `count = sum(1 for _ in passing)` instead, you'd get the same 0 and no exception at all. Rust treats "consuming an iterator" as a move, so you can't use it twice:

```text
error[E0382]: use of moved value: `passing`
   --> src/main.rs:5:17
    |
3   |     let passing = marks.iter().filter(|m| **m >= 60);
    |         ------- move occurs because `passing` has type `Filter<std::slice::Iter<'_, i32>, {closure@src/main.rs:3:39: 3:42}>`, which does not implement the `Copy` trait
4   |     let total: i32 = passing.sum();
    |                              ----- `passing` moved due to this method call
5   |     let count = passing.count();
    |                 ^^^^^^^ value used here after move
```

## Try this

1. Group the students by branch into a `HashMap<&str, Vec<&str>>` using `fold` or a `for` loop with `entry`.
2. Use `.chunks(2)` on `students` to make study pairs. What happens to the odd one out?
