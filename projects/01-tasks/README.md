# Project 1 · tasks

A to-do list for the terminal. Priorities, tags, due dates, overdue warnings, and a single JSON file you can back up or sync however you like.

```text
$ tasks add Submit DBMS assignment -p high -d 2026-12-05 -t college
Added #1: Submit DBMS assignment
$ tasks add Call home
Added #2: Call home
$ tasks add Book train tickets home --due 2026-12-20 -t travel -t family
Added #3: Book train tickets home
$ tasks add "Finish chapter 6 of the Rust book" -p low -t rust
Added #4: Finish chapter 6 of the Rust book
$ tasks done 2
Done #2: Call home
$ tasks list
 ID       PRIORITY DUE         TITLE                              TAGS
  1  [ ]  high     2026-12-05! Submit DBMS assignment             #college
  3  [ ]  medium   2026-12-20  Book train tickets home            #family #travel
  4  [ ]  low      -           Finish chapter 6 of the Rust book  #rust
$ tasks stats
4 tasks: 1 done, 3 open, 1 overdue
  high    1 open
  medium  1 open
  low     1 open
file: /home/you/.tasks.json
```

The `!` after a date means overdue. Tasks are sorted the way you'd actually want: overdue first, then by due date, then by priority.

## Run it

```bash
cargo run -p tasks -- add Read the ownership chapter -p high -t rust
cargo run -p tasks -- list

# or install it as a real command on your PATH
cargo install --path projects/01-tasks
tasks --help
```

By default tasks live in `~/.tasks.json`. Use `--file` or the `TASKS_FILE` environment variable to keep a separate list per project.

The Python twin has the exact same commands **and the same file format**, so you can add a task with one and list it with the other:

```bash
python3 projects/01-tasks/python/tasks.py list
```

## What's in here

```
src/
├── main.rs    argument parsing (clap) and printing. No logic.
├── lib.rs     re-exports, so tests and main.rs share one API
├── store.rs   load, change, save. Atomic writes. All the error types.
├── task.rs    Task and Priority, with serde attributes for the JSON format
└── date.rs    a tiny date type, written by hand on purpose
tests/
└── cli.rs     runs the real binary against a temp file
python/
├── tasks.py
└── test_tasks.py
```

## What you'll learn

- **Structuring a CLI.** `main.rs` only parses arguments and prints. Everything else is in a library crate, which is what makes it testable. This is the standard shape for Rust CLIs, and you'll reuse it in every later project.
- **clap's derive API.** The whole command-line interface, including `--help`, is generated from one `enum` with doc comments. Compare with the Python `argparse` setup.
- **serde.** `#[derive(Serialize, Deserialize)]` plus a few attributes (`skip_serializing_if`, `rename_all`, `default`) define the file format. The Python twin needs a hand-written `to_json`.
- **Error handling for real.** `StoreError` is an enum with one variant per failure: unreadable file, corrupt JSON, unknown id, empty title. Each gets a friendly message and a non-zero exit code. No panics on bad input (lesson 09).
- **Atomic file writes.** `save()` writes to `tasks.json.tmp` and then renames it over the original. If your laptop dies mid-save, you get the old file or the new one, never half of each. Small detail, and the kind interviewers love asking about.
- **Implementing traits for your own types.** `Date` implements `FromStr`, `Display`, `Ord`, `Serialize` and `Deserialize`, which is why clap can parse `--due 2026-12-05` straight into a `Date` (lesson 11).
- **Testing at two levels.** Unit tests inside `store.rs` and `date.rs`, plus end-to-end tests in `tests/cli.rs` that run the compiled binary. `TASKS_TODAY` pins "today" so the overdue tests don't break next month.

## Tests

```bash
cargo test -p tasks
python3 -m pytest projects/01-tasks/python
```

## Benchmark

```bash
bash projects/01-tasks/bench.sh
```

With 5,000 tasks, `tasks list --all` takes 11 ms in Rust and 90 ms in Python. On an empty list it's 1.5 ms vs 55 ms. Almost all of Python's time is interpreter startup, which is why so many popular CLI tools (ripgrep, fd, bat, uv) end up being written in compiled languages. Full numbers in [docs/benchmarks.md](../../docs/benchmarks.md).

## On your resume

> Built `tasks`, a command-line task manager in Rust with tagged priorities, due-date tracking and crash-safe atomic JSON storage; designed a typed error model and an end-to-end test suite, with startup 37x faster than an equivalent Python implementation.

Tweak the wording to match what you actually changed or added. Interviewers will ask.

## Take it further

1. **Edit command.** `tasks edit 3 --title "..." --due none`. Think about how to represent "clear the due date" vs "don't change it" (hint: `Option<Option<Date>>`).
2. **Swap in `chrono` or `jiff`** for the hand-written date type, and support `--due tomorrow` or `--due fri`.
3. **Colour output** with the `owo-colors` or `anstream` crate, but only when stdout is a terminal.
4. **File locking**, so two terminals running `tasks add` at the same time can't lose a task. Try to make it happen first.
5. **Recurring tasks** (`--every week`). This one touches every module, which is a good test of the structure.
