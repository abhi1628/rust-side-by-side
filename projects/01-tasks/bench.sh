#!/usr/bin/env bash
# How long does `tasks list` take with 5,000 tasks? Run from the repo root.
set -euo pipefail
cargo build --release -q -p tasks
mkdir -p bench-data
python3 - <<'PY'
import json, random
rng = random.Random(1)
tasks = [{
    "id": i, "title": f"Task number {i} about {rng.choice(['dbms', 'os', 'networks', 'rust', 'gym'])}",
    "priority": rng.choice(["low", "medium", "high"]),
    **({"due": f"2026-{rng.randint(1, 12):02d}-{rng.randint(1, 28):02d}"} if rng.random() < 0.6 else {}),
    "tags": sorted(rng.sample(["college", "home", "work", "exam", "travel"], rng.randint(0, 2))),
    "done": rng.random() < 0.3, "created": "2026-01-01",
} for i in range(1, 5001)]
json.dump({"version": 1, "next_id": 5001, "tasks": tasks}, open("bench-data/tasks.json", "w"))
PY
export TASKS_FILE=bench-data/tasks.json TASKS_TODAY=2026-12-08
hyperfine --warmup 3 -N \
  -n rust   'target/release/tasks list --all' \
  -n python 'python3 projects/01-tasks/python/tasks.py list --all'
echo
hyperfine --warmup 3 -N -n 'rust (empty list)' 'target/release/tasks --file bench-data/none.json list' \
  -n 'python (empty list)' 'python3 projects/01-tasks/python/tasks.py --file bench-data/none.json list'
