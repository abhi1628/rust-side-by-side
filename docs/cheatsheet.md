# Python to Rust cheat sheet

The things I looked up over and over in my first month. Lesson numbers point to where each idea is explained properly.

## Basics

| Python | Rust | Lesson |
|---|---|---|
| `x = 5` | `let x = 5;` (immutable) | 02 |
| `x = 5` then `x += 1` | `let mut x = 5; x += 1;` | 02 |
| `x: int = 5` | `let x: i64 = 5;` | 02 |
| `int`, `float`, `bool`, `str` | `i32`/`i64`/`u8`/`usize`, `f64`, `bool`, `String`/`&str` | 02, 10 |
| `None` | `Option::None` (only inside an `Option<T>`) | 08 |
| `print(f"{x} and {y!r}")` | `println!("{x} and {y:?}");` | 01 |
| `a if cond else b` | `if cond { a } else { b }` | 03 |
| `for i in range(10)` | `for i in 0..10` | 03 |
| `for i in range(1, 11)` | `for i in 1..=10` | 03 |
| `while True:` | `loop { }` | 03 |
| `match x: case ...` | `match x { ... }` (must be exhaustive) | 03, 08 |
| `def f(a: int) -> int:` | `fn f(a: i32) -> i32 { }` | 04 |
| `lambda x: x + 1` | `\|x\| x + 1` | 12 |
| `# comment` | `// comment`, `/// doc comment` | 01 |

## Data

| Python | Rust | Lesson |
|---|---|---|
| `[1, 2, 3]` | `vec![1, 2, 3]` | 10 |
| `xs.append(4)` | `xs.push(4)` | 10 |
| `len(xs)` | `xs.len()` | 10 |
| `xs[0]` | `xs[0]` (panics if out of range) or `xs.get(0)` (returns `Option`) | 10 |
| `xs[1:3]` | `&xs[1..3]` (a view, no copy) | 06 |
| `{"a": 1}` | `HashMap::from([("a", 1)])` | 10 |
| `d.get(k, 0)` | `*d.get(k).unwrap_or(&0)` | 10 |
| `d[k] = d.get(k, 0) + 1` | `*d.entry(k).or_insert(0) += 1` | 10 |
| `set()` | `HashSet::new()` | 10 |
| `(1, "a")` | `(1, "a")` | 04 |
| `@dataclass class P: x: int` | `#[derive(Debug, Clone)] struct P { x: i32 }` | 07 |
| `class Color(Enum)` | `enum Color { Red, Green }` (and variants can hold data) | 08 |
| `copy.deepcopy(x)` | `x.clone()` | 05 |
| `" ".join(words)` | `words.join(" ")` | 10 |
| `s.split(",")` | `s.split(',')` | 10 |
| `s.strip()` | `s.trim()` | 10 |
| `int(s)` | `s.parse::<i64>()` (returns a `Result`) | 09 |
| `str(n)` | `n.to_string()` | 10 |

## Comprehensions and iteration

| Python | Rust |
|---|---|
| `[f(x) for x in xs]` | `xs.iter().map(f).collect::<Vec<_>>()` |
| `[x for x in xs if p(x)]` | `xs.iter().filter(\|x\| p(x)).collect()` |
| `sum(xs)` | `xs.iter().sum()` |
| `any(p(x) for x in xs)` | `xs.iter().any(\|x\| p(x))` |
| `enumerate(xs)` | `xs.iter().enumerate()` |
| `zip(a, b)` | `a.iter().zip(b)` |
| `sorted(xs, key=f)` | `xs.sort_by_key(f)` (in place) |
| `reversed(xs)` | `xs.iter().rev()` |
| `itertools.pairwise(xs)` | `xs.windows(2)` |
| `next(iter, None)` | `iter.next()` |

## Errors

| Python | Rust | Lesson |
|---|---|---|
| `raise ValueError("bad")` | `return Err(MyError::Bad)` | 09 |
| `try: ... except E: ...` | `match f() { Ok(v) => ..., Err(e) => ... }` | 09 |
| letting an exception propagate | the `?` operator | 09 |
| `assert x > 0` | `assert!(x > 0)` | 09 |
| a crash with a traceback | `panic!`, `.unwrap()`, `.expect("why")` | 09 |

## Tooling

| Python | Rust |
|---|---|
| `python main.py` | `cargo run` |
| `pip install requests` | `cargo add reqwest` |
| `requirements.txt` / `pyproject.toml` | `Cargo.toml` |
| `venv` | not needed: dependencies are per project automatically |
| `pytest` | `cargo test` |
| `black` / `ruff format` | `cargo fmt` |
| `ruff check` / `pylint` | `cargo clippy` |
| `mypy` | the compiler, always on |
| `help(x)`, docstrings | `cargo doc --open`, `///` comments |
| PyPI | [crates.io](https://crates.io), docs at [docs.rs](https://docs.rs) |
