"""Lesson 06: borrowing. In Python every reference can read *and* write."""


def average(scores: list[int]) -> float:
    if not scores:
        return 0.0
    return sum(scores) / len(scores)


def curve(scores: list[int], bonus: int) -> None:
    for i, s in enumerate(scores):
        scores[i] = min(s + bonus, 100)
    scores.append(100)


def first_word(text: str) -> str:
    parts = text.split()
    return parts[0] if parts else ""  # this is a new string, not a view


def main() -> None:
    scores = [72, 88, 95, 61]

    r1 = scores
    r2 = scores
    print(f"avg = {average(r1):.1f} (len via r2: {len(r2)})")

    curve(scores, 5)
    print(f"after curve: {scores}, avg = {average(scores):.1f}")

    scores = [s for s in scores if s >= 70]  # build a new list, don't mutate in a loop
    print(f"passing only: {scores}")

    sentence = "borrow checker says hi"
    word = first_word(sentence)
    print(f"first word: {word!r}")

    fixed = (50, 60, 70)
    print(f"fixed avg = {average(list(fixed[1:])):.1f}")


if __name__ == "__main__":
    main()
