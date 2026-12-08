"""Lesson 01: hello, the Python way.

Run with: python3 lessons/01-hello/main.py Ada
"""

import sys


def main() -> None:
    name = sys.argv[1] if len(sys.argv) > 1 else "world"

    print(f"Hello, {name}!")

    lang = "Rust"
    year = 2015
    print(f"{lang} hit 1.0 in {year}, and nothing checked this line until it ran.")

    # repr() is the closest thing to Rust's {:?}
    print(f"{name!r} has {len(name.encode())} bytes")


if __name__ == "__main__":
    main()
