"""Lesson 16: asyncio, the Python way."""

from __future__ import annotations

import asyncio
import time
from dataclasses import dataclass


@dataclass
class Response:
    url: str
    status: int
    ms: int


async def fetch(url: str, ms: int) -> Response:
    await asyncio.sleep(ms / 1000)
    status = 404 if url.endswith("/missing") else 200
    return Response(url, status, ms)


JOBS = [
    ("https://example.com/a", 300),
    ("https://example.com/b", 200),
    ("https://example.com/missing", 100),
    ("https://example.com/c", 250),
    ("https://example.com/d", 150),
]


async def main() -> None:
    t = time.perf_counter()
    for url, ms in JOBS:
        await fetch(url, ms)
    print(f"sequential: {(time.perf_counter() - t) * 1000:>4.0f} ms")

    t = time.perf_counter()
    async with asyncio.TaskGroup() as tg:
        tasks = [tg.create_task(fetch(url, ms)) for url, ms in JOBS]
    responses = [task.result() for task in tasks]
    print(f"concurrent: {(time.perf_counter() - t) * 1000:>4.0f} ms")

    for r in sorted(responses, key=lambda r: r.ms):
        print(f"  {r.status} {r.url} ({r.ms} ms)")

    try:
        r = await asyncio.wait_for(fetch("https://example.com/slow", 500), timeout=0.12)
        print(f"slow request finished: {r.status}")
    except TimeoutError:
        print("slow request timed out after 120 ms")

    a = asyncio.create_task(fetch("https://mirror-1.example.com", 180))
    b = asyncio.create_task(fetch("https://mirror-2.example.com", 90))
    done, pending = await asyncio.wait({a, b}, return_when=asyncio.FIRST_COMPLETED)
    for p in pending:
        p.cancel()
    print(f"winner: {done.pop().result().url}")


if __name__ == "__main__":
    asyncio.run(main())
