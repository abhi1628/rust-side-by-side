# 11 · Traits and generics

```bash
cargo run -p l11-traits-generics
python3 lessons/11-traits-generics/main.py
```

## What's actually different

**Python checks behaviour at the last possible moment. Rust checks it at the first.** Python's duck typing says "if it has an `.area()` method, call it". If it doesn't, you find out when the call happens. A Rust trait says "this type promises to implement `area`", and the compiler checks that promise everywhere the type is used.

**Traits are like `Protocol`, but enforced and allowed to carry code.** The `describe` method in `Shape` has a default body that every implementor gets for free. Python's `Protocol` can't do that, which is why the Python file needs a separate `ShapeBase` mixin.

**You can implement your trait for types you didn't write.** `impl Shape for i32` is legal (as long as you own either the trait or the type). That's how Rust libraries add methods to standard types without monkey-patching.

**Two ways to call through a trait.**

- `&impl Shape` (static dispatch). The compiler stamps out a specialised copy of the function per type. No runtime cost at all. This is the default you should reach for.
- `Box<dyn Shape>` (dynamic dispatch). One function, a lookup table at runtime, and you can mix different types in one `Vec`. This is how *every* Python method call works.

**Generics with bounds.** `fn largest<T: PartialOrd + Copy>` works for any type that can be compared and copied, and fails at compile time for anything else. Python's `TypeVar` is a hint to mypy. Try `largest([1, "a"])` in Python and you get a runtime `TypeError` from inside `max`.

## Where Python would bite you

Someone adds a new shape and forgets a method:

```python
class Triangle:
    def __init__(self, base, height):
        self.base, self.height = base, height

    # forgot area()


total_area([Circle(1), Triangle(2, 3)])
# AttributeError: 'Triangle' object has no attribute 'area'
```

In Rust a type is only a `Shape` if it implements every required method, and you can only put `Shape`s in the list:

```text
error[E0277]: the trait bound `Triangle: Shape` is not satisfied
  --> src/main.rs:11:37
   |
11 |     println!("{}", total_area(&[&c, &t]));
   |                                     ^^ unsatisfied trait bound
   |
help: the trait `Shape` is not implemented for `Triangle`
  --> src/main.rs:3:1
   |
 3 | struct Triangle { base: f64, height: f64 }
   | ^^^^^^^^^^^^^^^
```

## Try this

1. Implement `Shape` for a new `Triangle`. Notice what the compiler tells you if you only write `area`.
2. Add `impl Shape for f64` that treats the number as the side of a square. Then call `print_shape(&2.0)`. Could you do this to Python's `float`?
