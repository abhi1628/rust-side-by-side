"""Lesson 03: control flow, the Python way."""


def grade(score: int) -> str:
    match score:
        case s if 90 <= s <= 100:
            return "A"
        case s if 80 <= s <= 89:
            return "B"
        case s if 70 <= s <= 79:
            return "C"
        case s if 60 <= s <= 69:
            return "D"
        case s if 0 <= s <= 59:
            return "F"
        case _:
            return "?"


def main() -> None:
    temperature = 31
    advice = "stay inside" if temperature > 30 else "go outside"
    print(f"{temperature}°C: {advice}")

    line = []
    for n in range(1, 16):
        match (n % 3, n % 5):
            case (0, 0):
                line.append("FizzBuzz")
            case (0, _):
                line.append("Fizz")
            case (_, 0):
                line.append("Buzz")
            case _:
                line.append(str(n))
    print(" ".join(line), "")

    # Python's loops can't return a value, so we keep state outside.
    attempts = 0
    while True:
        attempts += 1
        if attempts * attempts > 200:
            first_square_over_200 = attempts * attempts
            break
    print(f"first square over 200: {first_square_over_200} (after {attempts} tries)")

    countdown = 3
    parts = []
    while countdown > 0:
        parts.append(f"{countdown}...")
        countdown -= 1
    print(" ".join(parts), "liftoff")

    # No labeled break in Python. A flag, a function + return, or for/else.
    found = False
    for row in range(5):
        for col in range(5):
            if row * col == 6:
                print(f"found 6 at ({row}, {col})")
                found = True
                break
        if found:
            break

    print(" ".join(f"{s}->{grade(s)}" for s in [95, 83, 71, 64, 12, 140]), "")


if __name__ == "__main__":
    main()
