# Project 3 · minisearch

A full-text search engine you can point at any folder of notes, docs or code. It indexes files in parallel on every CPU core and ranks results with **BM25**, the same scoring function used by Elasticsearch, OpenSearch and Lucene.

Try it on this repository:

```text
$ minisearch index . -o bench-data/repo.json
Indexed 112 files (3439 distinct terms) in 18.72ms using 4 threads -> bench-data/repo.json

$ minisearch search -i bench-data/repo.json mutex arc threads -n 3
 1. 13.945  lessons/15-threads/src/main.rs
              //! Lesson 15: threads. Real parallelism, with data races ruled out at compile time.
 2. 13.755  lessons/15-threads/README.md
              # 15 · Threads and "fearless concurrency"
 3. 8.140   lessons/14-smart-pointers/README.md
              | Several owners across threads | `Arc<T>` | always (with the GIL) |
```

Or on something bigger, like your Python installation's standard library (about 6,000 files on my machine):

```bash
minisearch index "$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["stdlib"])')" -o bench-data/pystd.json
minisearch search -i bench-data/pystd.json thread pool executor
```

## Run it

```bash
cargo run --release -p minisearch -- index ~/notes -o notes.json
cargo run --release -p minisearch -- search -i notes.json binary search tree
cargo run --release -p minisearch -- index ~/notes -o notes.json -j 1   # single-threaded, for comparison

python3 projects/03-minisearch/python/minisearch.py index ~/notes -o notes.json
python3 projects/03-minisearch/python/minisearch.py search -i notes.json binary search tree
```

The Rust and Python versions use the **same index file format** and give identical rankings. You can build the index with one and search it with the other.

It indexes `.txt .md .rst .rs .py .toml .c .h .js .ts .java .go`, skips hidden folders, `target/`, `node_modules/`, `__pycache__/` and `venv/`, and skips files over 2 MB.

## How it works

1. **Walk** the folder with an explicit stack (no recursion, no symlink loops) and sort the file list, so document ids are stable between runs and between languages.
2. **Split** the list into one contiguous chunk per thread.
3. **Index** each chunk on its own thread with `std::thread::scope`. Each thread builds a private inverted index: `term -> [(doc_id, count), ...]`. No locks, no shared state, nothing to race on.
4. **Merge** the partial indexes in order, shifting each chunk's doc ids by the number of documents before it.
5. **Search**: for each query term, look up its postings and add up the BM25 score per document. Sort by score.

BM25 in one sentence: a document scores higher when it contains the query term often (with diminishing returns), when the term is rare across the whole collection, and when the document isn't padded out with lots of other text. The whole formula is about ten lines in `index.rs`.

## What you'll learn

- **Data parallelism with scoped threads** (lesson 15). Threads borrow slices of the file list directly, which is only allowed because `thread::scope` guarantees they finish first. Compare with Python, which has to use processes and pickle every result back to the parent.
- **Map-reduce without a framework.** Per-thread partial results plus a merge step is the pattern behind Hadoop, Spark and `rayon`'s `fold`/`reduce`. Here you can see all of it.
- **Inverted indexes.** The core data structure of every search engine, built from a `HashMap<String, Vec<(u32, u32)>>`.
- **Information retrieval maths**: TF, IDF, document length normalisation, BM25.
- **Determinism.** The test `thread_count_does_not_change_results` builds the index with 1 and 8 threads and asserts identical results. Parallel code that gives different answers on different runs is a bug, and you should test for it.
- **Amdahl's law, in practice.** 4 threads gives about 2x, not 4x, because the merge and the JSON writing are single-threaded. Measuring that is more useful than any textbook explanation.

## Tests

```bash
cargo test -p minisearch
python3 -m pytest projects/03-minisearch/python
```

## Benchmark

```bash
bash projects/03-minisearch/bench.sh            # indexes your Python stdlib
bash projects/03-minisearch/bench.sh ~/code     # or any folder you like
```

On 5,845 files: Rust takes **1.52 s** on one thread and **0.79 s** on four. Python takes **9.35 s** in one process and **7.37 s** with four, using about 4.5x more memory. Python's multiprocessing barely helps because every worker's partial index has to be pickled and copied back to the parent process. Details in [docs/benchmarks.md](../../docs/benchmarks.md).

## On your resume

> Implemented `minisearch`, a full-text search engine in Rust with multi-threaded map-reduce indexing and BM25 relevance ranking; indexes ~6,000 source files in under a second, 9x faster than a multiprocessing Python implementation using 4.5x less memory.

## Take it further

1. **Fix the bottleneck.** Profile first (`cargo install flamegraph`). Then try merging partial indexes in parallel by sharding terms (thread *i* owns terms whose hash ends in *i*).
2. **Binary index format.** Loading JSON is most of the search time. Try `bincode` or `postcard`, or design your own format and memory-map it.
3. **Phrase queries** (`"borrow checker"`). You'll need to store term positions, not just counts.
4. **Incremental updates.** Re-index only files whose modification time changed.
5. **Unicode-aware tokenizing** with the `unicode-segmentation` crate, so `café` is one term instead of `caf`. Keep the Python twin in sync, and keep the cross-language test passing.
6. **Swap `std::thread` for `rayon`** and see how much code disappears.
