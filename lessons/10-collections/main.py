"""Lesson 10: list, str, dict, set, sorted dict, deque."""

from collections import Counter, defaultdict, deque

TEXT = "the quick brown fox jumps over the lazy dog the fox sleeps"


def main() -> None:
    temps = [31.5, 29.0, 33.2]
    temps.append(35.1)
    temps.sort()
    print(f"temps sorted: {temps}, hottest: Some({temps[-1]})")
    print(f"temps.get(10) = {temps[10] if len(temps) > 10 else None}")

    greeting = "namaste"
    greeting += ", world"  # strings are immutable: this builds a new one
    view = greeting[:7]  # a copy, not a view
    print(f"{greeting} / {view} / {greeting.upper()}")

    counts = Counter(TEXT.split())
    top = sorted(counts.items(), key=lambda kv: (-kv[1], kv[0]))
    print(f"top 3 words: {top[:3]}")

    by_length: dict[int, list[str]] = defaultdict(list)
    for word in set(TEXT.split()):
        by_length[len(word)].append(word)
    print("words by length:", {k: sorted(v) for k, v in sorted(by_length.items())})

    common = sorted(set("rust") & set("python"))
    print(f"letters in both 'rust' and 'python': {common}")

    queue = deque(["first", "second"])
    queue.appendleft("urgent")
    queue.append("last")
    jobs = []
    while queue:
        jobs.append(queue.popleft())
    print(" ".join(jobs), "")


if __name__ == "__main__":
    main()
