"""Lesson 09: exceptions, the Python way."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass
class Config:
    host: str
    port: int
    workers: int


class ConfigError(Exception):
    pass


def parse_pairs(text: str) -> dict[str, str]:
    pairs: dict[str, str] = {}
    for i, raw in enumerate(text.splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if "=" not in line:
            raise ConfigError(f"line {i}: expected key=value, got {line!r}")
        key, value = line.split("=", 1)
        pairs[key.strip()] = value.strip()
    return pairs


def required(pairs: dict[str, str], key: str) -> str:
    try:
        return pairs[key]
    except KeyError:
        raise ConfigError(f"missing required key {key!r}") from None


def parse_number(pairs: dict[str, str], key: str, value: str, max_value: int) -> int:
    try:
        n = int(value)
    except ValueError as e:
        raise ConfigError(f"{key!r} is not a valid number: {e}") from e
    # Rust's u16/u8 reject out-of-range numbers for us. Here we check by hand.
    if not 0 <= n <= max_value:
        raise ConfigError(f"{key!r} is not a valid number: too large for the target type")
    return n


def parse_config(text: str) -> Config:
    pairs = parse_pairs(text)
    host = required(pairs, "host")
    port = parse_number(pairs, "port", required(pairs, "port"), 65_535)
    workers = parse_number(pairs, "workers", pairs.get("workers", "4"), 255)
    return Config(host, port, workers)


def main() -> None:
    inputs = [
        "host = localhost\nport = 8080\n# comment\nworkers = 8",
        "host = localhost\nport = 80800",
        "host = localhost",
        "host localhost",
    ]
    for text in inputs:
        try:
            cfg = parse_config(text)
        except ConfigError as e:
            print(f"err: {e}")
        else:
            print(f"ok:  {cfg.host}:{cfg.port} with {cfg.workers} workers")


if __name__ == "__main__":
    main()
