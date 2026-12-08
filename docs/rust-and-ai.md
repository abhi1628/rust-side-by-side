# Rust and the AI boom

Here's something that surprises most people: **if you do AI or data work in Python today, you're probably already running a lot of Rust.** You just can't see it, because it's wrapped in a Python package.

Python is still the language AI is *written* in. Notebooks, training scripts, glue code, research. That isn't changing. What's changing is what's underneath. For twenty years, "the fast part" of a Python library meant C or C++. More and more, it means Rust.

## Where it's already happening

**Tokenizers.** Before a language model reads your text, the text is split into tokens. Hugging Face's `tokenizers` library, which most open models use, has a Rust core with Python bindings. OpenAI's `tiktoken` is the same pattern: Rust inside, Python outside. Tokenizing a few gigabytes of training data in pure Python would take hours.

**Model files.** `safetensors`, the format you see on almost every model page on Hugging Face, was built because the old way of saving PyTorch models (Python's `pickle`) can run arbitrary code when you load a file. Downloading a model shouldn't be able to take over your machine. The safetensors reference implementation is written in Rust.

**Data frames.** `polars` is a DataFrame library written in Rust that is often several times faster than pandas on the same machine and handles data larger than memory. A lot of data pipelines that feed models have quietly switched.

**Validation.** `pydantic` v2 moved its core (`pydantic-core`) to Rust and got much faster. FastAPI uses pydantic for every request, so if you've built an API with FastAPI (project 4's Python twin does), Rust was validating your JSON.

**Python tooling.** `ruff` (linter and formatter) and `uv` (package manager) from Astral are written in Rust and are 10 to 100 times faster than the tools they replace. They spread through the Python world so quickly that in March 2026 OpenAI announced it was acquiring Astral and folding the tools into Codex. OpenAI had already rewritten its Codex command-line coding agent from TypeScript to Rust in 2025, citing performance and security.

**ML frameworks in pure Rust.** Hugging Face's `candle` is a minimal ML framework for running models (including LLMs) without Python at all, useful for small binaries, serverless functions and running in the browser through WebAssembly. `burn` is a full deep-learning framework in Rust. `mistral.rs` serves LLMs.

**Serving and infrastructure.** Hugging Face's Text Generation Inference used a Rust server in front of the Python model code (it's now in maintenance mode, but it was one of the first big examples of the pattern). Vector databases like Qdrant and LanceDB are written in Rust. When an AI product needs to answer thousands of requests a second, the layer handling the network and the queue is increasingly Rust.

## Why Rust, and not C++?

The honest answer is a mix of four things:

1. **Speed without a garbage collector.** Same league as C++. Lesson 15 and the benchmarks in this repo show the kind of gap you get over pure Python.
2. **Safety.** Tokenizers and file parsers read untrusted input all day. A buffer overflow in a tokenizer is a security hole in every app that uses it. Rust rules out that whole class of bug.
3. **Threads you can trust.** Python's GIL means real parallelism has to come from somewhere else. Rust code can release the GIL and use every core, and the compiler guarantees there are no data races (lesson 15). The `analyze_file` function in project 5 does exactly this.
4. **PyO3 and maturin.** This is the underrated one. Making a Python package from Rust is easy now. Project 5 does it in about 140 lines of glue, and `maturin` builds the wheel. Doing the same in C++ is a much bigger job.

## What this means if you're learning

You don't need to choose between Python and Rust. The most valuable people in a lot of AI and data teams right now are the ones who can write the Python *and* drop into Rust when a hot path needs it. That's exactly the skill project 5 builds: take a slow piece of Python, rewrite the core in Rust, ship it as a package, and keep the Python API the same.

If you want a project idea after finishing this repo, try one of these:

- A tokenizer for a language you speak, exposed to Python with PyO3. Compare it against a pure Python version.
- A small embedding search service: project 4, but with vectors and cosine similarity instead of BM25.
- Run a small model with `candle` and serve it from project 4's axum server.

## Further reading

- [Hugging Face tokenizers](https://github.com/huggingface/tokenizers)
- [safetensors](https://github.com/huggingface/safetensors) and why it exists
- [candle](https://github.com/huggingface/candle), [burn](https://github.com/tracel-ai/burn)
- [polars](https://pola.rs)
- [PyO3 user guide](https://pyo3.rs) and [maturin](https://www.maturin.rs)
- [OpenAI to acquire Astral](https://openai.com/index/openai-to-acquire-astral), March 2026
- [OpenAI rewrites Codex CLI in Rust](https://www.infoq.com/news/2025/06/codex-cli-rust-native-rewrite), InfoQ, June 2025
