"""Run with: python3 -m pytest projects/04-searchd/python"""

from __future__ import annotations

from pathlib import Path

import pytest
from fastapi.testclient import TestClient
from searchd import MAX_LIMIT, Index, create_app


@pytest.fixture
def client(tmp_path: Path) -> TestClient:
    (tmp_path / "rust.md").write_text("Rust has ownership and borrowing.\nNo garbage collector.")
    (tmp_path / "python.md").write_text("Python has a garbage collector and the GIL.")
    return TestClient(create_app(Index.build(tmp_path, 1)))


def test_health(client: TestClient) -> None:
    body = client.get("/health").json()
    assert body["status"] == "ok" and body["docs"] == 2


def test_search_hits_and_snippets(client: TestClient) -> None:
    body = client.get("/search", params={"q": "garbage collector", "limit": 5}).json()
    assert [h["path"] for h in body["hits"]] == ["python.md", "rust.md"]
    assert all("garbage" in h["snippet"] for h in body["hits"])


def test_empty_query_is_400(client: TestClient) -> None:
    res = client.get("/search", params={"q": " "})
    assert res.status_code == 400
    assert res.json() == {"error": "missing query parameter q"}


def test_limit_is_clamped(client: TestClient) -> None:
    body = client.get("/search", params={"q": "rust", "limit": 100000}).json()
    assert len(body["hits"]) <= MAX_LIMIT
