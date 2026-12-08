# 06 · Borrowing

```bash
cargo run -p l06-borrowing
python3 lessons/06-borrowing/main.py
```

Lesson 05 showed that moving things around gets tedious fast. Borrowing is how real Rust code passes data around: you lend a value out, and you get it back automatically when the borrow ends.

## The one rule

At any moment, a value can have **either**

- any number of shared borrows (`&T`), **or**
- exactly one mutable borrow (`&mut T`).

Never both. That's it. That rule is the "borrow checker", and it's the thing people fight for their first month. It's also why Rust code has no data races and no iterator invalidation bugs, for free.

## What's actually different

**Every Python reference is a `&mut`.** Anyone holding a reference to your list can change it. Python trusts you. Rust makes the function signature say whether it will change your data: `fn average(scores: &[i32])` promises to only read, `fn curve(scores: &mut Vec<i32>, ...)` tells you it will write.

**Borrowing is visible at the call site.** `curve(&mut scores, 5)` — you can see from the caller that `scores` might change. In Python, `curve(scores, 5)` looks the same whether it mutates or not.

**Slices are views, not copies.** `&fixed[1..]` and `first_word(&sentence)` don't allocate anything. Python's `fixed[1:]` and `text.split()[0]` both create new objects.

**`*s = ...` dereferences.** When you have `&mut i32` and want to change the number it points to, you write through it with `*`. Python never shows you this because everything is already a reference.

## Where Python would bite you

Removing items from a list while iterating over it:

```python
nums = [2, 4, 6, 7]
for i, n in enumerate(nums):
    if n % 2 == 0:
        nums.remove(n)
print(nums)  # [4, 7]   <- 4 was even. It got skipped.
```

No error. The list shifts under the loop and an element gets skipped. In Rust the loop holds a shared borrow of `nums`, so asking for a mutable one inside it is rejected:

```text
error[E0502]: cannot borrow `nums` as mutable because it is also borrowed as immutable
 --> src/main.rs:5:13
  |
3 |     for (i, n) in nums.iter().enumerate() {
  |                   -----------------------
  |                   |
  |                   immutable borrow occurs here
  |                   immutable borrow later used here
4 |         if n % 2 == 0 {
5 |             nums.remove(i);
  |             ^^^^^^^^^^^^^^ mutable borrow occurs here
```

The fix is `nums.retain(|n| n % 2 != 0)`, which is both correct and faster.

## Try this

1. Add `println!("{}", r1.len());` right after the `curve(...)` call. What does the compiler say, and why is it right?
2. Change `average` to take `&Vec<i32>`. Which call in `main` stops compiling?
