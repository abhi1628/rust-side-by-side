"""Lesson 07: classes, the Python way (dataclasses keep it short)."""

from __future__ import annotations

import copy
from dataclasses import dataclass, field


@dataclass
class Account:
    owner: str
    balance_paise: int = 0
    history: list[int] = field(default_factory=list)

    def deposit(self, amount: int) -> None:
        self.balance_paise += amount
        self.history.append(amount)

    def withdraw(self, amount: int) -> None:
        if amount > self.balance_paise:
            raise ValueError(f"insufficient funds: have {rupees(self.balance_paise)}, need {rupees(amount)}")
        self.balance_paise -= amount
        self.history.append(-amount)

    def transactions(self) -> int:
        return len(self.history)

    def __str__(self) -> str:
        return f"{self.owner}: {rupees(self.balance_paise)}"


def rupees(paise: int) -> str:
    return f"₹{paise // 100}.{paise % 100:02d}"


@dataclass(frozen=True)
class Celsius:
    value: float


def main() -> None:
    acct = Account("Asha")
    acct.deposit(150_000)
    acct.deposit(25_050)

    try:
        acct.withdraw(500_000)
    except ValueError as e:
        print(f"withdraw failed: {e}")
    acct.withdraw(10_000)

    print(acct)
    print(f"{acct.transactions()} transactions")

    snapshot = copy.deepcopy(acct)
    acct.deposit(1)
    print(f"snapshot == acct? {str(snapshot == acct).lower()}")

    print(repr(snapshot))

    t = Celsius(36.6)
    print(f"body temp {t.value:.1f}°C")


if __name__ == "__main__":
    main()
