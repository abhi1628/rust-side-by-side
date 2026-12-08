"""Lesson 13: lifetimes. Python's garbage collector makes them invisible."""

from __future__ import annotations

from dataclasses import dataclass


def longest(a: str, b: str) -> str:
    return a if len(a) >= len(b) else b


def domain(email: str) -> str | None:
    _, at, d = email.partition("@")
    return d if at else None


@dataclass
class Highlight:
    line_no: int
    text: str  # a copy of the line, not a view into the document


def find_highlights(doc: str, needle: str) -> list[Highlight]:
    return [Highlight(i, line.strip()) for i, line in enumerate(doc.splitlines(), start=1) if needle in line]


def status_text(code: int) -> str:
    return {200: "OK", 404: "Not Found", 500: "Internal Server Error"}.get(code, "Unknown")


def main() -> None:
    a = "ownership"
    b = "borrowing"
    print(f"longest: {longest(a, b)}")
    result = longest(a, "rust")
    print(f"longest with a literal: {result}")

    d = domain("asha@iitb.ac.in")
    print(f"domain: {'None' if d is None else f'Some({d!r})'}".replace("'", '"'))

    doc = (
        "Rust has no garbage collector.\n"
        "Every value has one owner, and its owner decides when memory is freed.\n"
        "Borrowing lets you use data without owning it.\n"
        "Lifetimes prove that borrowed data is still alive."
    )
    for h in find_highlights(doc, "own"):
        print(f"  line {h.line_no}: {h.text}")

    for code in (200, 404, 418):
        print(code, status_text(code))


if __name__ == "__main__":
    main()
