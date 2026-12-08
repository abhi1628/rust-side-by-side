#!/usr/bin/env bash
# Index your own Python installation's standard library. Run from the repo root.
set -euo pipefail
cargo build --release -q -p minisearch
mkdir -p bench-data
CORPUS="${1:-$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["stdlib"])')}"
CPUS="$(python3 -c 'import os; print(os.cpu_count())')"
echo "corpus: $CORPUS"
hyperfine --warmup 1 --runs 5 -N \
  -n "rust, 1 thread"           "target/release/minisearch index $CORPUS -o bench-data/rs.json -j 1" \
  -n "rust, $CPUS threads"      "target/release/minisearch index $CORPUS -o bench-data/rs.json -j $CPUS" \
  -n "python, 1 process"        "python3 projects/03-minisearch/python/minisearch.py index $CORPUS -o bench-data/py.json -j 1" \
  -n "python, $CPUS processes"  "python3 projects/03-minisearch/python/minisearch.py index $CORPUS -o bench-data/py.json -j $CPUS"
echo
hyperfine --warmup 2 -N \
  -n "rust search"   "target/release/minisearch search -i bench-data/rs.json thread pool executor" \
  -n "python search" "python3 projects/03-minisearch/python/minisearch.py search -i bench-data/py.json thread pool executor"
