"""Lesson 05: ownership, or what Python does instead (shared references)."""


def consume(items: list[str]) -> int:
    return len(items)


def add_item(items: list[str], item: str) -> list[str]:
    items.append(item)
    return items


class Noisy:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        # CPython usually runs this when the refcount hits zero.
        # Other Pythons (PyPy) may run it much later, or never.
        print(f"  dropping {self.name}")


def main() -> None:
    a = ["milk", "eggs"]
    b = a  # not a move and not a copy: two names, one list
    print(f"b = {b}")

    c = b.copy()
    c = add_item(c, "bread")
    print(f"b = {b}")
    print(f"c = {c}")

    n = consume(c)
    print(f"consumed {n} items")
    print(f"c is still usable: {c}")  # nothing was "moved"

    x = 5
    y = x
    print(f"x={x} y={y} (ints are immutable, so sharing is harmless)")

    print("entering scope")

    def scope() -> None:
        _first = Noisy("first")
        _second = Noisy("second")
        print("  inside scope")

    scope()  # order of __del__ calls is an implementation detail
    print("left scope")


if __name__ == "__main__":
    main()
