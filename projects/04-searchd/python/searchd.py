"""searchd: the Python twin, with FastAPI. Same endpoints, same JSON.

    pip install -r requirements.txt
    python3 searchd.py --index ../../../bench-data/index.json

It reuses the Python minisearch from project 3, the same way the Rust server
depends on the Rust minisearch crate.
"""

from __future__ import annotations

import argparse
import sys
import time
from pathlib import Path

from fastapi import FastAPI, HTTPException, Query
from fastapi.responses import FileResponse, JSONResponse

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "03-minisearch" / "python"))
from minisearch import Index, snippet  # noqa: E402

MAX_LIMIT = 50
SNIPPET_CHARS = 160
STATIC = Path(__file__).resolve().parents[1] / "static" / "index.html"


def create_app(index: Index) -> FastAPI:
    app = FastAPI(title="searchd")
    started = time.monotonic()
    counters = {"requests": 0, "searches": 0}  # one event loop thread, so no lock needed

    @app.exception_handler(HTTPException)
    async def json_error(_request, exc: HTTPException) -> JSONResponse:
        return JSONResponse({"error": exc.detail}, status_code=exc.status_code)

    @app.get("/")
    async def home() -> FileResponse:
        return FileResponse(STATIC)

    @app.get("/health")
    async def health() -> dict:
        counters["requests"] += 1
        return {"status": "ok", "docs": len(index.docs), "terms": len(index.terms)}

    @app.get("/stats")
    async def stats() -> dict:
        counters["requests"] += 1
        return {
            "requests": counters["requests"],
            "searches": counters["searches"],
            "uptime_secs": int(time.monotonic() - started),
        }

    # A plain `def` (not `async def`): FastAPI runs it in a thread pool, the
    # same idea as Tokio's spawn_blocking in the Rust version.
    @app.get("/search")
    def search(q: str = "", limit: int = Query(10)) -> dict:
        counters["requests"] += 1
        query = q.strip()
        if not query:
            raise HTTPException(400, "missing query parameter q")
        counters["searches"] += 1
        start = time.perf_counter()
        hits = []
        for hit in index.search(query, max(1, min(limit, MAX_LIMIT))):
            try:
                text = (Path(index.root) / hit.path).read_bytes().decode("utf-8", "replace")
                snip = snippet(text, query, SNIPPET_CHARS)
            except OSError:
                snip = None
            hits.append({"path": hit.path, "score": hit.score, "snippet": snip})
        return {"query": query, "took_ms": (time.perf_counter() - start) * 1000, "hits": hits}

    return app


def main() -> None:
    import uvicorn

    ap = argparse.ArgumentParser(description="Serve a minisearch index over HTTP.")
    ap.add_argument("-i", "--index", type=Path, default=Path("index.json"))
    ap.add_argument("--host", default="127.0.0.1")
    ap.add_argument("--port", type=int, default=8000)
    args = ap.parse_args()

    index = Index.load(args.index)
    print(f"loaded {len(index.docs)} docs from {args.index}")
    uvicorn.run(create_app(index), host=args.host, port=args.port, log_level="warning")


if __name__ == "__main__":
    main()
