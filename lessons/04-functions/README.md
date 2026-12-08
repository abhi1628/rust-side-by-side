# 04 · Functions

```bash
cargo run -p l04-functions
python3 lessons/04-functions/main.py
```

## What's actually different

**Types are mandatory on the signature, optional everywhere else.** Inside a function Rust infers almost everything. At the boundary you spell it out. That's a deliberate trade: function signatures are the contract other people read, so they should be explicit.

**The last expression is the return value.** No `return` needed, and no semicolon. Put a `;` after `width * height` and you'll get a "mismatched types: expected `f64`, found `()`" error. That error confuses everyone exactly once.

**No default or keyword arguments.** Rust keeps function calls boring on purpose. You'll see three substitutes in real code: an `Option` parameter, two differently-named functions, or a builder struct (lesson 07).

**`()` is a real type.** A function with no return type returns `()`, pronounced "unit". It's the honest version of Python's implicit `None`.

**Type hints vs types.** Python's `-> float` is a comment that tools like mypy can check if you run them. Rust's `-> f64` is checked every single build and you cannot opt out.

## Where Python would bite you

A form field arrives as a string and goes straight into a maths function.

```python
def area(width: float, height: float) -> float:
    return width * height


width = "3"  # from request.form["width"]
print(area(width, 4))  # prints 3333. No error.
```

`"3" * 4` is string repetition, so you get `"3333"`. The type hints didn't help because Python ignores them at runtime. This kind of bug ends up in a database and gets noticed by a customer.

```text
error[E0308]: mismatched types
 --> src/main.rs:6:25
  |
6 |     println!("{}", area(width, 4.0));
  |                    ---- ^^^^^ expected `f64`, found `&str`
  |                    |
  |                    arguments to this function are incorrect
```

## Try this

1. Add a semicolon after `width * height` and read the error carefully.
2. `min_max(&[])` will panic. Change the return type to `Option<(i32, i32)>` so an empty slice returns `None` instead.
