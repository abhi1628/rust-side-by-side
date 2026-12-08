#!/usr/bin/env bash
# Load-test both servers with oha (cargo install oha). Run from the repo root.
# Needs: an index at bench-data/rs.json (run projects/03-minisearch/bench.sh first)
# and the Python deps: pip install -r projects/04-searchd/python/requirements.txt
set -euo pipefail
cargo build --release -q -p searchd
INDEX="${INDEX:-bench-data/rs.json}"
URL_PATH='/search?q=thread+pool+executor&limit=10'

target/release/searchd -i "$INDEX" -a 127.0.0.1:3000 > /dev/null &
RUST_PID=$!
python3 projects/04-searchd/python/searchd.py -i "$INDEX" --port 8000 > /dev/null &
PY_PID=$!
trap 'kill $RUST_PID $PY_PID 2>/dev/null' EXIT

until curl -sf localhost:3000/health > /dev/null && curl -sf localhost:8000/health > /dev/null; do sleep 0.5; done

echo "== rust (axum + tokio)"
oha -z 10s -c 50 --no-tui "http://127.0.0.1:3000$URL_PATH" | sed -n '1,12p'
echo "== python (fastapi + uvicorn)"
oha -z 10s -c 50 --no-tui "http://127.0.0.1:8000$URL_PATH" | sed -n '1,12p'

for pid in $RUST_PID $PY_PID; do
  echo "pid $pid resident memory: $(( $(ps -o rss= -p $pid) / 1024 )) MiB"
done
