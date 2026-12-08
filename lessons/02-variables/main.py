"""Lesson 02: variables, mutability, and types, the Python way."""

MAX_LEVEL = 100  # a "constant" by convention only; nothing stops reassignment


def main() -> None:
    score = 10
    score = 20  # perfectly legal, which is the point of the lesson
    score = 10

    lives = 3
    lives -= 1
    print(f"score={score}, lives={lives}")

    level = "42"
    level = int(level)  # rebinding to a new type, like Rust's shadowing
    print(f"level {level} of {MAX_LEVEL}")

    small = 255
    big = -9_000_000_000
    ratio = 0.1 + 0.2
    ok = True
    letter = "é"  # Python has no char type; this is a str of length 1
    print(small, big, ratio, "true" if ok else "false", letter)

    # Python ints are arbitrary precision. To mimic u8 you do it by hand.
    print("checked:   ", None if small + 1 > 255 else small + 1)
    print("wrapping:  ", (small + 1) % 256)
    print("saturating:", min(small + 1, 255))

    total = lives * 1.5  # int * float silently becomes float
    print(f"total = {total}")

    # Python's // floors and % follows the sign of the divisor.
    # To match Rust's truncating `/` you need int(-7 / 2).
    print(f"-7 / 2 = {int(-7 / 2)}   -7 % 2 = {-7 - 2 * int(-7 / 2)}")
    print(f"floor div: {-7 // 2}")


if __name__ == "__main__":
    main()
