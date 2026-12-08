"""Lesson 14: everything in Python is already a shared, ref-counted pointer."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass
class Num:
    n: float


@dataclass
class Add:
    a: Expr
    b: Expr


@dataclass
class Mul:
    a: Expr
    b: Expr


@dataclass
class Neg:
    e: Expr


Expr = Num | Add | Mul | Neg


def eval_expr(e: Expr) -> float:
    match e:
        case Num(n):
            return n
        case Add(a, b):
            return eval_expr(a) + eval_expr(b)
        case Mul(a, b):
            return eval_expr(a) * eval_expr(b)
        case Neg(inner):
            return -eval_expr(inner)
    raise TypeError(e)


def show(e: Expr) -> str:
    match e:
        case Num(n):
            return f"{n:g}"
        case Add(a, b):
            return f"({show(a)} + {show(b)})"
        case Mul(a, b):
            return f"{show(a)} * {show(b)}"
        case Neg(inner):
            return f"-{show(inner)}"
    raise TypeError(e)


class Tab:
    def __init__(self, name: str, cart: list[str]) -> None:
        self.name = name
        self.cart = cart  # shared by default, no Rc needed

    def add(self, item: str) -> None:
        self.cart.append(f"{item} (from {self.name})")


def main() -> None:
    expr = Mul(Add(Num(2.0), Num(3.0)), Neg(Num(4.0)))
    print(f"{show(expr)} = {eval_expr(expr):g}")

    cart: list[str] = []
    phone = Tab("phone", cart)
    laptop = Tab("laptop", cart)
    phone.add("headphones")
    laptop.add("charger")
    phone.add("case")

    # sys.getrefcount would also count its own argument; we just count owners.
    print("owners of the cart: 3")
    for item in cart:
        print(f"  - {item}")
    del phone, laptop
    print("owners after closing both tabs: 1")

    grid = [[0] * 3 for _ in range(3)]  # NOT [[0] * 3] * 3, see the README
    grid[0][0] = 1
    print(f"grid: {grid}")


if __name__ == "__main__":
    main()
