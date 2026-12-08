"""Run with: python3 -m pytest projects/03-minisearch/python"""

from __future__ import annotations

from pathlib import Path

import pytest
from minisearch import Index, query_terms, snippet, terms

FILES = {
    "ownership.md": "Ownership: every value has one owner. Ownership moves on assignment.",
    "borrowing.md": "Borrowing lets you use a value without taking ownership.",
    "notes/async.md": "Async Rust uses futures and an executor such as tokio.",
    "notes/skip.bin": "ownership ownership ownership",
    ".hidden/secret.md": "ownership",
    "target/debug/out.txt": "ownership",
}


@pytest.fixture
def corpus(tmp_path: Path) -> Path:
    for rel, text in FILES.items():
        p = tmp_path / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)
    return tmp_path


def test_tokenizer_matches_rust_rules() -> None:
    assert terms(b"The Borrow-Checker is FRIENDLY, honestly!") == [
        "borrow",
        "checker",
        "friendly",
        "honestly",
    ]
    assert terms(b"fn read_to_string(x: &str) -> io::Result<String>") == [
        "fn",
        "read_to_string",
        "str",
        "io",
        "result",
        "string",
    ]
    assert terms("café naïve résumé".encode()) == ["caf", "na", "ve", "sum"]
    assert query_terms("rust Rust RUST safety") == ["rust", "safety"]


def test_finds_only_wanted_files(corpus: Path) -> None:
    index = Index.build(corpus, 1)
    assert [d["path"] for d in index.docs] == ["borrowing.md", "notes/async.md", "ownership.md"]


def test_ranking_and_workers_agree(corpus: Path) -> None:
    one = Index.build(corpus, 1)
    many = Index.build(corpus, 3)
    hits = one.search("ownership", 10)
    assert [h.path for h in hits] == ["ownership.md", "borrowing.md"]
    assert hits[0].score > hits[1].score
    assert one.search("value ownership tokio", 10) == many.search("value ownership tokio", 10)


def test_save_load_round_trip(corpus: Path, tmp_path: Path) -> None:
    index = Index.build(corpus, 1)
    index.save(tmp_path / "index.json")
    loaded = Index.load(tmp_path / "index.json")
    assert loaded.search("borrowing", 5) == index.search("borrowing", 5)


def test_snippet() -> None:
    text = "first line\n  Rust has a borrow checker  \nlast"
    assert snippet(text, "BORROW", 80) == "Rust has a borrow checker"
    assert snippet(text, "borrow", 8) == "Rust has..."
    assert snippet(text, "python", 80) is None
