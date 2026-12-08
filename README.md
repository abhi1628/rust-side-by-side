# Rust, side by side with Python

Rust from absolute zero to five real projects, where **every single Rust program has a Python twin that does the same thing**. Same input, same output, same tests. You read them next to each other and the differences stop being abstract.

```
lessons/05-ownership/
├── src/main.rs     <- Rust
├── main.py         <- the same program in Python
└── README.md       <- what's actually different, and where Python would bite you
```

It's written for two kinds of people: Python developers who keep hearing about Rust, and students who've never written either and want to learn both properly. If you're the second kind, read the Python file first. It'll make the Rust one easier.

## Why I made this

I'm a Python person. I've written it, taught it and debugged it for years, and for a long time I never felt the need to look anywhere else. Then I kept hearing that OpenAI and Anthropic were rewriting parts of their tooling in Rust, and that most of the fast Python libraries I already relied on had Rust underneath. That made me curious enough to sit down and actually learn it. It took months of reading, writing small programs, getting stuck on the borrow checker and slowly getting unstuck. This repo is what came out the other side: the course I wish I'd had when I started, written for my students and for anyone else coming to Rust from Python.

There's no shortage of Rust material. The Rust Book is excellent. Rustlings is excellent. But almost everything I found assumes you either already know C++, or that you'll take "the borrow checker prevents bugs" on faith.

I didn't want faith. I wanted to see the bug.

So every lesson here ends with a section called **"Where Python would bite you"**: a small, realistic Python program that runs, looks fine, and is wrong. Then the same thing in Rust, and the actual compiler error that stops it. Not a made-up error, the real output from `rustc`, so you learn to read them. That section is the reason this repo exists.

The second reason is the projects. Most tutorials end with a to-do app and leave you there. Here, the five projects build on each other, each one is something you could put on a resume without embarrassment, and each one is benchmarked against its Python twin with numbers you can reproduce yourself.

## The path

### Part 1: the language (16 lessons)

| # | Lesson | The Python bug it catches |
|---|---|---|
| 01 | [Hello, and what Cargo does](lessons/01-hello) | A typo in a branch that rarely runs |
| 02 | [Variables and types](lessons/02-variables) | `total + line` where `line` is a string |
| 03 | [Control flow](lessons/03-control-flow) | A `match` that silently returns `None` |
| 04 | [Functions](lessons/04-functions) | `area("3", 4)` returning `"3333"` |
| 05 | [**Ownership**](lessons/05-ownership) | Two names for one list |
| 06 | [**Borrowing**](lessons/06-borrowing) | Removing items while looping |
| 07 | [Structs and methods](lessons/07-structs) | `acct.balence = 0` creating a new attribute |
| 08 | [Enums and Option](lessons/08-enums-and-option) | `'NoneType' object has no attribute` |
| 09 | [Errors without exceptions](lessons/09-errors) | The `ValueError` nobody caught |
| 10 | [Collections and strings](lessons/10-collections) | Floats as dict keys |
| 11 | [Traits and generics](lessons/11-traits-generics) | Duck typing a duck that can't quack |
| 12 | [Iterators and closures](lessons/12-iterators-closures) | Reusing an exhausted generator |
| 13 | [Lifetimes](lessons/13-lifetimes) | (honestly, mostly a C problem, and I say so) |
| 14 | [Box, Rc, RefCell](lessons/14-smart-pointers) | `[[0] * 3] * 3` |
| 15 | [Threads](lessons/15-threads) | `counter += 1` from four threads |
| 16 | [Async with Tokio](lessons/16-async) | Forgetting `await` |

Lessons 05 and 06 are the hard ones. Take your time there. Everything after builds on them.

### Part 2: five projects that grow into each other

| | Project | What it is | Rust vs Python |
|---|---|---|---|
| 1 | [**tasks**](projects/01-tasks) | A to-do CLI with priorities, tags, due dates and safe file writes | starts **37x** faster |
| 2 | [**logscope**](projects/02-logscope) | Streams multi-GB web server logs in constant memory: status codes, top paths, latency percentiles | **8x** faster, 5x less memory |
| 3 | [**minisearch**](projects/03-minisearch) | A search engine: parallel indexing and BM25 ranking (the algorithm behind Elasticsearch) | **9x** faster to index, 4x less memory |
| 4 | [**searchd**](projects/04-searchd) | An async HTTP API and web UI on top of project 3, with axum and Tokio | **36x** more requests/sec |
| 5 | [**logscope-py**](projects/05-logscope-py) | Project 2 compiled into a real Python package with PyO3 | **9x** faster, from Python |

How they connect: project 1 teaches CLI structure, serde and testing. Project 2 is about raw speed and memory. Project 3 adds threads. Project 4 takes project 3's library, unchanged, and puts it behind an async web server. Project 5 takes project 2's library, unchanged, and makes it importable from Python. That last step is how most Rust actually reaches Python developers today: `pydantic`, `polars`, `tokenizers`, `ruff` and `uv` are all Rust under the hood.

Every project README ends with a suggested resume bullet and a list of ways to take it further.

### Part 3: the story

- [Why is it called Rust?](docs/why-rust.md) The fungus, the broken elevator, Mozilla, and how a side project ended up in the Linux kernel.
- [Rust and the AI boom](docs/rust-and-ai.md) Why the Python AI stack is increasingly Rust underneath, and what that means for you.
- [Python to Rust cheat sheet](docs/cheatsheet.md) The table I wish I'd had on day one.
- [Benchmarks](docs/benchmarks.md) All the numbers, how they were measured, and the caveats.

## Getting started

You need Rust and Python 3.11+. Full instructions (Windows too) are in [docs/setup.md](docs/setup.md), but on Linux or macOS it's:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

git clone https://github.com/abhi1628/rust-side-by-side
cd rust-side-by-side

cargo run -p l01-hello -- yourname
python3 lessons/01-hello/main.py yourname
```

Every lesson is a package in one Cargo workspace, named `l` + its folder name, so `cargo run -p l05-ownership` runs lesson 05. The first build downloads a few dependencies and takes a minute. After that it's fast.

Run all the Rust tests:

```bash
cargo test --workspace
```

And the Python ones:

```bash
pip install -r projects/04-searchd/python/requirements.txt   # pytest, fastapi, uvicorn
python3 -m pytest projects/
```

## How to use this repo

**If you're new to programming:** go in order. Read the Python version, run it, then read the Rust version, run it, then read the lesson README. Do the "Try this" exercises. Break things on purpose and read the compiler errors; they're the best teacher in the language.

**If you know Python:** skim 01 to 04, slow down hard at 05 and 06, then go at your own pace. You can start the projects after lesson 09 and come back for 15 and 16 when project 3 and 4 need them.

**Either way:** read the [Rust Book](https://doc.rust-lang.org/book/) alongside this. This repo is the "show me" companion to the Book's "tell me".

## A few opinions, up front

- Rust isn't "better than Python". I use both every week. Python is faster to write, Rust is faster to run and harder to get wrong. The projects are built to show you when that trade is worth it, and the benchmarks include cases where it barely matters.
- The code here is meant to be read. It's idiomatic, `cargo clippy` with pedantic lints is clean, and `cargo fmt` and `ruff` are enforced in CI. But where a clever trick would make a lesson harder to follow, I picked the boring version.
- The projects avoid big frameworks where they'd hide the interesting part. Project 1 parses its own dates. Project 3 uses plain `std::thread` instead of `rayon`. Each README says what you'd use in production instead.

## Repository layout

```
.
├── lessons/          16 lessons, each a Cargo package + main.py + README
├── projects/         5 projects, each with src/, tests, a python/ twin, bench.sh
├── docs/             the story, the AI chapter, setup, cheat sheet, benchmarks
├── Cargo.toml        the workspace: one `cargo build` builds everything
└── .github/          CI: fmt, clippy, tests for Rust and Python
```

## Contributing

Found a bug, an unclear explanation, or a better "where Python would bite you" example? Issues and PRs are very welcome, see [CONTRIBUTING.md](CONTRIBUTING.md). Translations of the lesson READMEs would be lovely too.

## License

MIT. Use it in your classes, your study group, your own repo. A link back is appreciated but not required.

— Prof. Abhishek Singh ([@abhi1628](https://github.com/abhi1628))
