"""Lesson 04: functions, the Python way."""

from collections.abc import Callable


def area(width: float, height: float) -> float:
    # The hints are documentation. Python doesn't enforce them at runtime.
    return width * height


def safe_divide(a: float, b: float) -> float | None:
    if b == 0.0:
        return None
    return a / b


def min_max(values: list[int]) -> tuple[int, int]:
    return min(values), max(values)


def greet(name: str, greeting: str = "Hello") -> str:
    return f"{greeting}, {name}!"


def log(message: str) -> None:
    print(f"[log] {message}")


def apply_twice(f: Callable[[int], int], x: int) -> int:
    return f(f(x))


def add_three(x: int) -> int:
    return x + 3


def main() -> None:
    print(f"area = {area(3.0, 4.5)}")
    # Python's repr of an optional float, formatted to look like Rust's Option.
    show = lambda v: "None" if v is None else f"Some({v})"  # noqa: E731
    print(f"10 / 4 = {show(safe_divide(10.0, 4.0))}")
    print(f"10 / 0 = {show(safe_divide(10.0, 0.0))}")

    lo, hi = min_max([7, -2, 19, 4])
    print(f"min={lo} max={hi}")

    print(greet("Ada"))
    print(greet("Linus", "Hey"))

    log("functions done")

    print(f"apply_twice(add_three, 10) = {apply_twice(add_three, 10)}")


if __name__ == "__main__":
    main()
