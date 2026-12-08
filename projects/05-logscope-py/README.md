# Project 5 · logscope-py

The last step, and the one I'd show in an interview: take the Rust log analyzer from project 2 and make it a normal Python package. Python code calls it with a plain `import`, gets a plain `dict` back, and runs about 9x faster than the pure-Python version.

```python
import logscope_rs

summary = logscope_rs.analyze_file("access.log", top=5)
print(summary["latency"])  # {'p50': 31, 'p95': 174, 'p99': 401, 'max': 15924}

logscope_rs.parse_line('1.2.3.4 - - [08/Dec/2026:14:03:11 +0530] "GET /api HTTP/1.1" 200 512 "-" "curl" 0.04')
# {'ip': '1.2.3.4', 'hour': 14, 'method': 'GET', 'path': '/api', 'status': 200, 'bytes': 512, 'latency_ms': 40}

stats = logscope_rs.LogStats()  # streaming: feed it lines as they arrive
stats.feed_many(lines)
stats.summary()
```

This is the pattern behind `polars`, `pydantic`, `tokenizers`, `orjson`, `ruff` and many more: **Rust inside, Python outside.** See [Rust and the AI boom](../../docs/rust-and-ai.md) for why it's taking over.

## Build and use it

```bash
cd projects/05-logscope-py
python3 -m venv .venv && source .venv/bin/activate
pip install maturin pytest

maturin develop --release        # compiles the Rust and installs it into the venv
python3 -c "import logscope_rs; print(logscope_rs.parse_line('nope'))"   # None

python3 -m pytest tests/
python3 bench.py ../../bench-data/access.log
```

`maturin build --release` produces a wheel (`.whl`) in `target/wheels/` that you can `pip install` anywhere with the same OS and Python version. Publishing to PyPI for every platform is one GitHub Actions workflow away; `maturin generate-ci github` writes it for you.

## What's in here

```
src/lib.rs           ~140 lines of glue: Rust types in, Python dicts out
logscope_rs.pyi      type stubs, so editors and mypy understand the module
pyproject.toml       tells pip to build with maturin
tests/               checks the Rust module against the pure-Python logscope
bench.py             times both, in the same Python process
```

All the actual parsing and statistics come from `projects/02-logscope`, unchanged. This crate just depends on it.

## What you'll learn

- **PyO3.** `#[pyfunction]`, `#[pyclass]`, `#[pymethods]`, `#[pymodule]`, and how Rust types map to Python types (`Option` to `None`, `Vec<(String, u64)>` to a list of tuples, `u64` to `int`).
- **Releasing the GIL.** `analyze_file` wraps the heavy work in `py.detach(...)`, so other Python threads keep running while Rust reads the file. That's real parallelism from Python, without multiprocessing.
- **Errors across the boundary.** An `io::Error` in Rust becomes an `OSError` in Python, so callers can use the `try/except` they already know.
- **Boundary cost.** `feed()` per line crosses from Python into Rust a million times. `feed_many()` crosses once per batch. Time both. This is the reason numpy and polars want you to work on whole arrays instead of looping.
- **Packaging.** `pyproject.toml` + maturin is the modern, standard way to ship compiled Python packages.
- **Testing for equivalence.** The key test runs the pure-Python implementation and the Rust module on the same generated log and asserts the summaries are identical. If you optimise the Rust, that test tells you if you broke something.

## Benchmark

```text
$ python3 bench.py ../../bench-data/access.log
file: ../../bench-data/access.log (149 MB)

pure Python                     4.203 s
logscope_rs.analyze_file        0.467 s

9.0x faster, same answer: True
```

## On your resume

> Packaged a Rust log-analysis engine as a native Python extension using PyO3 and maturin, releasing the GIL during processing; delivered a 9x speed-up over pure Python behind an unchanged Python API, with type stubs and equivalence tests against the reference implementation.

## Troubleshooting

- **`cargo test --workspace` fails to link with Python errors.** The crate links against your Python when built outside maturin. Install the Python development headers (`sudo apt install python3-dev` on Debian/Ubuntu), or skip it with `cargo test --workspace --exclude logscope-py`.
- **`ModuleNotFoundError: logscope_rs`.** You ran `maturin develop` with a different Python than the one you're using now. Activate the same venv.
- **Windows.** Works, but you need the MSVC build tools from the setup guide. WSL is simpler.

## Take it further

1. **Return a real class** instead of a dict: a `#[pyclass] Summary` with typed attributes. Better autocompletion, slightly more glue.
2. **Accept any file-like object** (`io.BytesIO`, an open gzip file) instead of only a path.
3. **Parallel `analyze_files(paths)`** that processes several logs on several threads and merges the results.
4. **Publish it.** Use `maturin generate-ci github`, push a tag, and get wheels for Linux, macOS and Windows on TestPyPI.
5. **Wrap project 3 too**: a `minisearch` Python package with `Index.build()` and `Index.search()`.
