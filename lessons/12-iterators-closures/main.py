"""Lesson 12: comprehensions, generators and lambdas."""

from dataclasses import dataclass
from functools import reduce
from itertools import count, islice, pairwise


@dataclass
class Student:
    name: str
    marks: int
    branch: str


def main() -> None:
    students = [
        Student("Asha", 91, "CSE"),
        Student("Ravi", 58, "ECE"),
        Student("Meera", 76, "CSE"),
        Student("Kabir", 84, "ME"),
        Student("Zoya", 39, "ECE"),
    ]

    passed = [s.name for s in students if s.marks >= 60]
    print(f"passed: {passed}")

    total = sum(s.marks for s in students)
    avg = total / len(students)
    topper = max(students, key=lambda s: s.marks).name
    print(f"average {avg:.1f}, topper Some({topper!r})")

    cutoff = 75
    distinctions = sum(1 for s in students if s.marks >= cutoff)
    print(f"{distinctions} distinctions (cutoff {cutoff})")

    first_ece = next((i for i, s in enumerate(students) if s.branch == "ECE"), None)
    print(
        f"any CSE failed? {any(s.branch == 'CSE' and s.marks < 60 for s in students)}  "
        f"all above 30? {all(s.marks > 30 for s in students)}  "
        f"first ECE at index Some({first_ece})"
    )

    medals = ["gold", "silver", "bronze"]
    ranked = sorted(students, key=lambda s: s.marks, reverse=True)
    for i, (s, medal) in enumerate(zip(ranked, medals, strict=False), start=1):
        print(f"  {i}. {s.name} ({s.marks}) - {medal}")

    weekly_scores = [62, 70, 68, 81, 90]
    improvements = [b - a for a, b in pairwise(weekly_scores)]
    print(f"week-on-week change: {improvements}")

    squares = (n * n for n in count(1))
    first_three = list(islice((n for n in squares if n % 7 == 1), 3))
    print(f"first three squares that are 1 mod 7: {first_three}")

    csv = reduce(lambda acc, s: f"{acc},{s.name}" if acc else s.name, students, "")
    print(f"csv: {csv}")

    calls = 0

    def counter() -> int:
        nonlocal calls  # Python needs nonlocal; Rust needs `mut`
        calls += 1
        return calls

    counter()
    counter()
    print(f"closure was called {counter()} times")


if __name__ == "__main__":
    main()
