#!/usr/bin/env bash
# Rust vs Python on a 1,000,000-line access log. Run from the repo root.
set -euo pipefail
cargo build --release -q -p logscope
mkdir -p bench-data
[ -f bench-data/access.log ] || python3 projects/02-logscope/scripts/gen_logs.py --lines 1000000 > bench-data/access.log
hyperfine --warmup 1 --runs 5 -N \
  -n rust   'target/release/logscope bench-data/access.log' \
  -n python 'python3 projects/02-logscope/python/logscope.py bench-data/access.log'
