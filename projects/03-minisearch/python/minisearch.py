"""minisearch: the Python twin. Same tokenizer, same BM25, same index file.

    python3 minisearch.py index ~/notes -o index.json
    python3 minisearch.py search -i index.json borrow checker

Threads wouldn't help here because of the GIL (lesson 15), so indexing uses
a process pool. Each worker returns its partial index, which gets pickled and
copied back to the parent. That copying is part of the cost you'll see in
the benchmark.
"""

from __future__ import annotations

import argparse
import json
import math
import os
import sys
import time
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from dataclasses import dataclass
from pathlib import Path

STOP_WORDS = frozenset(
    "a an and are as at be by for from if in is it of on or that the this to was with".split()  # noqa: SIM905
)
EXTENSIONS = {"txt", "md", "rst", "rs", "py", "toml", "c", "h", "js", "ts", "java", "go"}
SKIP_DIRS = {"target", "node_modules", "__pycache__", "venv"}
MAX_FILE_BYTES = 2 * 1024 * 1024
MAX_TERM_LEN = 40
K1, B = 1.2, 0.75

# bytes.translate table: keep ASCII letters/digits/underscore (lowercased), turn
# everything else into a space. Then split() does the rest. This is the
# fastest pure-Python tokenizer I could come up with that matches the Rust rules.
_KEEP = set(b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_")
_TABLE = bytes((b | 0x20) if 65 <= b <= 90 else (b if b in _KEEP else 32) for b in range(256))


def terms(data: bytes) -> list[str]:
    return [
        w.decode("ascii")
        for w in data.translate(_TABLE).split()
        if 2 <= len(w) <= MAX_TERM_LEN and w.decode("ascii") not in STOP_WORDS
    ]


def query_terms(query: str) -> list[str]:
    return list(dict.fromkeys(terms(query.encode("utf-8"))))


def find_files(root: Path) -> list[tuple[str, str]]:
    found = []
    stack = [root]
    while stack:
        d = stack.pop()
        with os.scandir(d) as it:
            for entry in it:
                if entry.is_dir(follow_symlinks=False):
                    if not entry.name.startswith(".") and entry.name not in SKIP_DIRS:
                        stack.append(Path(entry.path))
                elif entry.is_file(follow_symlinks=False):
                    ext = entry.name.rsplit(".", 1)[-1] if "." in entry.name else ""
                    if ext in EXTENSIONS and entry.stat(follow_symlinks=False).st_size <= MAX_FILE_BYTES:
                        rel = Path(entry.path).relative_to(root).as_posix()
                        found.append((rel, entry.path))
    found.sort()
    return found


def index_chunk(files: list[tuple[str, str]]) -> tuple[list[dict], dict[str, list[list[int]]]]:
    docs: list[dict] = []
    postings: dict[str, list[list[int]]] = {}
    for rel, path in files:
        try:
            with open(path, "rb") as f:
                data = f.read()
        except OSError:
            continue
        doc_id = len(docs)
        words = terms(data)
        for term, tf in Counter(words).items():
            postings.setdefault(term, []).append([doc_id, tf])
        docs.append({"path": rel, "len": len(words)})
    return docs, postings


@dataclass
class Hit:
    path: str
    score: float


class Index:
    def __init__(self, root: str, docs: list[dict], postings: dict[str, list[list[int]]]) -> None:
        self.root = root
        self.docs = docs
        self.terms = postings

    @classmethod
    def build(cls, root: Path, workers: int) -> Index:
        files = find_files(root)
        size = max(1, -(-len(files) // max(1, workers)))
        chunks = [files[i : i + size] for i in range(0, len(files), size)]
        if workers <= 1:
            partials = [index_chunk(c) for c in chunks]
        else:
            with ProcessPoolExecutor(workers) as pool:
                partials = list(pool.map(index_chunk, chunks))

        docs: list[dict] = []
        merged: dict[str, list[list[int]]] = {}
        for part_docs, part_terms in partials:
            offset = len(docs)
            docs.extend(part_docs)
            for term, plist in part_terms.items():
                target = merged.setdefault(term, [])
                target.extend([doc + offset, tf] for doc, tf in plist)
        return cls(str(root), docs, merged)

    def search(self, query: str, limit: int) -> list[Hit]:
        n = len(self.docs)
        avg_len = sum(d["len"] for d in self.docs) / n if n else 0.0
        scores: dict[int, float] = {}
        for term in query_terms(query):
            plist = self.terms.get(term)
            if not plist:
                continue
            df = len(plist)
            idf = math.log((n - df + 0.5) / (df + 0.5) + 1.0)
            for doc, tf in plist:
                length = self.docs[doc]["len"]
                norm = tf * (K1 + 1.0) / (tf + K1 * (1.0 - B + B * length / avg_len))
                scores[doc] = scores.get(doc, 0.0) + idf * norm
        hits = [Hit(self.docs[d]["path"], s) for d, s in scores.items()]
        hits.sort(key=lambda h: (-h.score, h.path))
        return hits[:limit]

    def save(self, path: Path) -> None:
        with open(path, "w", encoding="utf-8") as f:
            json.dump({"root": self.root, "docs": self.docs, "terms": self.terms}, f, separators=(",", ":"))

    @classmethod
    def load(cls, path: Path) -> Index:
        with open(path, encoding="utf-8") as f:
            raw = json.load(f)
        return cls(raw["root"], raw["docs"], raw["terms"])


def snippet(text: str, query: str, max_chars: int) -> str | None:
    wanted = set(query_terms(query))
    for line in text.splitlines():
        if wanted.intersection(terms(line.encode("utf-8"))):
            line = line.strip()
            return line if len(line) <= max_chars else line[:max_chars] + "..."
    return None


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="minisearch", description="A small full-text search engine.")
    sub = ap.add_subparsers(dest="command", required=True)
    ix = sub.add_parser("index")
    ix.add_argument("dir", type=Path)
    ix.add_argument("-o", "--output", type=Path, default=Path("index.json"))
    ix.add_argument("-j", "--threads", type=int, default=os.cpu_count() or 4, help="worker processes")
    se = sub.add_parser("search")
    se.add_argument("query", nargs="+")
    se.add_argument("-i", "--index", type=Path, default=Path("index.json"))
    se.add_argument("-n", "--limit", type=int, default=10)
    args = ap.parse_args(argv)

    try:
        if args.command == "index":
            start = time.perf_counter()
            index = Index.build(args.dir, args.threads)
            built = time.perf_counter() - start
            index.save(args.output)
            print(
                f"Indexed {len(index.docs)} files ({len(index.terms)} distinct terms) in "
                f"{built:.2f}s using {args.threads} processes -> {args.output}"
            )
        else:
            index = Index.load(args.index)
            query = " ".join(args.query)
            hits = index.search(query, args.limit)
            if not hits:
                print(f'No results for "{query}"')
            for rank, hit in enumerate(hits, start=1):
                print(f"{rank:>2}. {hit.score:<7.3f} {hit.path}")
                try:
                    text = (Path(index.root) / hit.path).read_bytes().decode("utf-8", "replace")
                except OSError:
                    continue
                if (line := snippet(text, query, 100)) is not None:
                    print(f"              {line}")
    except OSError as e:
        print(f"error: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
