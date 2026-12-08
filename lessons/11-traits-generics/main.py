"""Lesson 11: protocols and generics, the Python way."""

from __future__ import annotations

import math
from collections.abc import Sequence
from dataclasses import dataclass
from typing import Generic, Protocol, TypeVar


class Shape(Protocol):
    def area(self) -> float: ...
    def name(self) -> str: ...
    def describe(self) -> str: ...


class ShapeBase:
    """Python protocols can't carry default methods, so we add a mixin."""

    def area(self) -> float:
        raise NotImplementedError

    def name(self) -> str:
        raise NotImplementedError

    def describe(self) -> str:
        return f"{self.name()} with area {self.area():.2f}"


@dataclass
class Circle(ShapeBase):
    radius: float

    def area(self) -> float:
        return math.pi * self.radius * self.radius

    def name(self) -> str:
        return f"circle(r={self.radius:g})"


@dataclass
class Rect(ShapeBase):
    w: float
    h: float

    def area(self) -> float:
        return self.w * self.h

    def name(self) -> str:
        return f"rect({self.w:g}x{self.h:g})"

    def describe(self) -> str:
        kind = "square" if self.w == self.h else "rectangle"
        return f"{kind} {self.w:g}x{self.h:g} with area {self.area():.2f}"


def print_shape(shape: Shape) -> None:
    print(f"  {shape.describe()}")


def total_area(shapes: Sequence[Shape]) -> float:
    return sum(s.area() for s in shapes)


T = TypeVar("T")


def largest(items: Sequence[T]) -> T | None:
    return max(items) if items else None  # type: ignore[type-var]


@dataclass
class Labeled(Generic[T]):
    label: str
    value: T

    def show(self) -> str:
        return f"{self.label} = {self.value}"


def some(v: object) -> str:
    return "None" if v is None else f"Some({v!r})"


def main() -> None:
    print("static dispatch:")
    print_shape(Circle(1.5))
    print_shape(Rect(2.0, 2.0))

    shapes: list[Shape] = [Circle(1.0), Rect(3.0, 4.0), Rect(2.0, 5.0)]
    print("dynamic dispatch:")
    for s in shapes:
        print(f"  {s.describe()}")
    print(f"total area: {total_area(shapes):.2f}")

    print(f"largest i32: {some(largest([3, 9, -2, 7]))}")
    print(f"largest f64: {some(largest([0.5, 2.25, 1.0]))}")
    print(f"largest char: {some(largest(['r', 'u', 's', 't']))}")
    print(f"largest of nothing: {some(largest([]))}")

    print(Labeled("pi", math.pi).show())
    print(Labeled("lang", "Rust").show())


if __name__ == "__main__":
    main()
