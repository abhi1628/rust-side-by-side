# Setup

You need two things: Rust (through `rustup`) and Python 3.11 or newer. Everything else is optional and only needed for benchmarks or project 5.

## Rust

**Linux and macOS**

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Restart your terminal, then check:

```bash
rustc --version
cargo --version
```

**Windows**

Download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs). It will ask to install the Visual Studio C++ Build Tools if you don't have them. Say yes; Rust uses Microsoft's linker on Windows. Alternatively, use WSL and follow the Linux steps, which is what I'd recommend if you're also going to do project 5.

This repo uses the 2024 edition, so you need Rust 1.85 or newer. `rustup update` gets you the latest.

## Python

Any Python from 3.11 up works. Check with `python3 --version`. The lessons only use the standard library. The projects need `pytest`, and project 4's Python twin needs FastAPI:

```bash
python3 -m venv .venv
source .venv/bin/activate        # Windows: .venv\Scripts\activate
pip install -r projects/04-searchd/python/requirements.txt
```

## Editor

VS Code with the **rust-analyzer** extension is the most common setup and it's very good: inline types, errors as you type, go to definition into the standard library. RustRover (JetBrains) is the other popular choice and is free for non-commercial use. Install the Python extension too so both halves of each lesson get proper highlighting.

Turn on "format on save". `cargo fmt` and `ruff format` will keep everything consistent with the rest of the repo.

## For the benchmarks (optional)

```bash
cargo install hyperfine   # command timing, used by every bench.sh
cargo install oha         # HTTP load testing, used by project 4
```

Both are themselves written in Rust, which feels appropriate.

## For project 5 (optional)

```bash
pip install maturin
```

`maturin` builds Rust code into a Python package. See [project 5](../projects/05-logscope-py) for the rest.

## Checking everything works

From the repo root:

```bash
cargo run -p l01-hello -- world
cargo test --workspace
python3 -m pytest projects/
```

If `cargo test` complains about Python while building project 5, see the troubleshooting section in its README.
