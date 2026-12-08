"""Lesson 15: threads vs processes in Python, and why the GIL matters."""

from __future__ import annotations

import os
import queue
import threading
import time
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor

LIMIT = 300_000


def is_prime(n: int) -> bool:
    if n < 2:
        return False
    d = 2
    while d * d <= n:
        if n % d == 0:
            return False
        d += 1
    return True


def count_primes(bounds: tuple[int, int]) -> int:
    start, end = bounds
    return sum(1 for n in range(start, end) if is_prime(n))


def chunks(limit: int, workers: int) -> list[tuple[int, int]]:
    size = -(-limit // workers)  # ceiling division
    return [(i * size, min((i + 1) * size, limit)) for i in range(workers)]


def main() -> None:
    workers = os.cpu_count() or 4

    t = time.perf_counter()
    single = count_primes((0, LIMIT))
    single_time = time.perf_counter() - t

    t = time.perf_counter()
    with ThreadPoolExecutor(workers) as pool:
        threaded = sum(pool.map(count_primes, chunks(LIMIT, workers)))
    thread_time = time.perf_counter() - t

    t = time.perf_counter()
    with ProcessPoolExecutor(workers) as pool:
        processes = sum(pool.map(count_primes, chunks(LIMIT, workers)))
    process_time = time.perf_counter() - t

    print(f"primes below {LIMIT}: {single}")
    print(f"  1 thread   : {single_time * 1000:>8.1f}ms")
    print(f"  {workers} threads  : {thread_time * 1000:>8.1f}ms  (the GIL keeps this ~single-core)")
    print(
        f"  {workers} processes: {process_time * 1000:>8.1f}ms  (same answer: {single == threaded == processes})"
    )

    log: list[str] = []
    lock = threading.Lock()

    def work(id: int) -> None:
        with lock:
            log.append(f"worker {id} done")

    threads = [threading.Thread(target=work, args=(i,)) for i in range(3)]
    for th in threads:
        th.start()
    for th in threads:
        th.join()
    print(f"log: {sorted(log)}")

    hits = 0

    def bump() -> None:
        nonlocal hits
        for _ in range(10_000):
            with lock:  # without the lock this is a race, see the README
                hits += 1

    threads = [threading.Thread(target=bump) for _ in range(4)]
    for th in threads:
        th.start()
    for th in threads:
        th.join()
    print(f"atomic counter: {hits} (expected 40000)")

    results: queue.Queue[tuple[int, int]] = queue.Queue()
    threads = [
        threading.Thread(target=lambda i=i: results.put((i, count_primes((i * 1000, (i + 1) * 1000)))))
        for i in range(3)
    ]
    for th in threads:
        th.start()
    for th in threads:
        th.join()
    print(f"primes per thousand: {sorted(results.get() for _ in range(3))}")


if __name__ == "__main__":
    main()
