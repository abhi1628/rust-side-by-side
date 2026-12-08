"""Lesson 08: tagged unions and None, the Python way."""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum


class Network(Enum):
    VISA = "Visa"
    RUPAY = "RuPay"


@dataclass
class Cash:
    pass


@dataclass
class Upi:
    vpa: str


@dataclass
class Card:
    last4: int
    network: Network


Payment = Cash | Upi | Card


def describe(p: Payment) -> str:
    match p:
        case Cash():
            return "cash"
        case Upi(vpa=vpa):
            return f"UPI to {vpa}"
        case Card(last4=last4, network=network):
            return f"{network.value} card ending {last4:04d}"


def fee_percent(p: Payment) -> float:
    match p:
        case Cash() | Upi():
            return 0.0
        case Card(network=Network.RUPAY):
            return 0.5
        case Card(network=Network.VISA):
            return 1.8
    raise AssertionError("unreachable")  # Python can't prove the match is complete


@dataclass
class User:
    id: int
    name: str
    email: str | None


def find_user(users: list[User], id: int) -> User | None:
    return next((u for u in users if u.id == id), None)


def main() -> None:
    payments: list[Payment] = [
        Cash(),
        Upi("asha@okbank"),
        Card(4242, Network.VISA),
        Card(7, Network.RUPAY),
    ]
    for p in payments:
        print(f"{describe(p):<28} fee {fee_percent(p):.1f}%")

    users = [User(1, "Asha", "asha@example.com"), User(2, "Ravi", None)]

    for id in (1, 2, 3):
        user = find_user(users, id)
        if user is not None:
            email = user.email or "(no email)"
            print(f"#{id}: {user.name} <{email}>")
        else:
            print(f"#{id}: no such user")

    if (user := find_user(users, 2)) is not None:
        print(f"found {user.name} with if-let")

    found = find_user(users, 3)
    name_len = len(found.name) if found else 0
    print(f"name length of #3: {name_len}")


if __name__ == "__main__":
    main()
