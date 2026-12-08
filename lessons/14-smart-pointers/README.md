# 14 · Smart pointers: Box, Rc, RefCell

```bash
cargo run -p l14-smart-pointers
python3 lessons/14-smart-pointers/main.py
```

## What's actually different

Here's a fun fact that makes this lesson click: **every Python variable is roughly an `Rc<RefCell<T>>`.** A reference-counted pointer to a heap object that anyone holding it can mutate. Rust makes you opt in to each of those properties separately, and only when you need them.

| You need | Rust | Python |
|---|---|---|
| Put something on the heap (recursive types, big values, trait objects) | `Box<T>` | always |
| Several owners of one value (single thread) | `Rc<T>` | always |
| Several owners across threads | `Arc<T>` | always (with the GIL) |
| Mutate through a shared reference | `RefCell<T>` (single thread), `Mutex<T>` (threads) | always |

**`Box` is just "on the heap, one owner".** The expression tree needs it because an `Expr` containing an `Expr` would otherwise be infinitely large. Python never has this problem because every field is already a pointer.

**`Rc` counts owners.** `Rc::clone(&cart)` doesn't copy the cart. It bumps a counter. When the last `Rc` is dropped, the cart is freed. CPython does exactly this for every object, every time you assign a variable.

**`RefCell` moves the borrow check to runtime.** Normally the compiler enforces "one writer or many readers". `RefCell` enforces the same rule while the program runs, and panics if you break it. Use it when you know something is safe but can't convince the compiler.

**The honest advice:** if your code is full of `Rc<RefCell<...>>`, you're probably writing Python in Rust. It works, but it's usually a sign the data could be structured differently, e.g. a `Vec` of items plus indices instead of a web of pointers.

## Where Python would bite you

Every Python learner hits this eventually:

```python
grid = [[0] * 3] * 3
grid[0][0] = 1
print(grid)  # [[1, 0, 0], [1, 0, 0], [1, 0, 0]]
```

`* 3` copied the *reference* three times, so all three rows are the same list. In Rust, `vec![vec![0; 3]; 3]` clones the inner vec, so you get three real rows. To get Python's behaviour you'd have to deliberately share one row with `Rc`, and even then Rust won't let you mutate it without also asking for `RefCell`:

```rust
let row = Rc::new(vec![0, 0, 0]);
let mut grid = vec![Rc::clone(&row), Rc::clone(&row), Rc::clone(&row)];
grid[0].push(1);
```

```text
error[E0596]: cannot borrow data in an `Rc` as mutable
 --> src/main.rs:5:5
  |
5 |     grid[0].push(1);
  |     ^^^^^^^ cannot borrow as mutable
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<Vec<i32>>`
```

Shared *and* mutable has to be spelled out. That's the whole design.

## Try this

1. Add a `Div` variant to `Expr`. What should `eval` return when dividing by zero? (Hint: lesson 09.)
2. In `main`, hold `cart.borrow()` in a variable and then call `phone.add(...)` while it's still alive. Run it. What does the panic say?
