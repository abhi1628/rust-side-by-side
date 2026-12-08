"""tasks: the Python twin of the Rust CLI. Same commands, same JSON file.

python3 tasks.py add Submit DBMS assignment -p high -d 2026-12-05 -t college
python3 tasks.py list
"""

from __future__ import annotations

import argparse
import json
import os
import sys
from dataclasses import asdict, dataclass, field
from datetime import UTC, date, datetime
from pathlib import Path

PRIORITIES = {"low": 0, "l": 0, "medium": 1, "med": 1, "m": 1, "high": 2, "h": 2}
PRIORITY_NAMES = ["low", "medium", "high"]


class StoreError(Exception):
    pass


def parse_date(text: str) -> date:
    try:
        if len(text) != 10:
            raise ValueError
        return date.fromisoformat(text)
    except ValueError:
        raise argparse.ArgumentTypeError(f"invalid date {text!r}, expected YYYY-MM-DD") from None


def parse_priority(text: str) -> str:
    try:
        return PRIORITY_NAMES[PRIORITIES[text.lower()]]
    except KeyError:
        raise argparse.ArgumentTypeError(f"unknown priority {text!r} (use low, medium or high)") from None


def today() -> date:
    override = os.environ.get("TASKS_TODAY")
    if override:
        return date.fromisoformat(override)
    return datetime.now(UTC).date()


@dataclass
class Task:
    id: int
    title: str
    created: str
    priority: str = "medium"
    due: str | None = None
    tags: list[str] = field(default_factory=list)
    done: bool = False

    def is_overdue(self, on: date) -> bool:
        return not self.done and self.due is not None and date.fromisoformat(self.due) < on

    def has_tag(self, tag: str) -> bool:
        return any(t.lower() == tag.lower() for t in self.tags)

    def to_json(self) -> dict[str, object]:
        # Match the Rust field order and skip empty optional fields.
        d = asdict(self)
        out: dict[str, object] = {"id": d["id"], "title": d["title"], "priority": d["priority"]}
        if self.due is not None:
            out["due"] = self.due
        if self.tags:
            out["tags"] = self.tags
        out["done"] = self.done
        out["created"] = self.created
        return out


class Store:
    def __init__(self, path: Path) -> None:
        self.path = path
        self.next_id = 1
        self.tasks: list[Task] = []
        try:
            raw = json.loads(path.read_text(encoding="utf-8"))
        except FileNotFoundError:
            return
        except (json.JSONDecodeError, UnicodeDecodeError) as e:
            raise StoreError(f"{path} is not a valid task file: {e}") from e
        except OSError as e:
            raise StoreError(f"could not access {path}: {e}") from e
        try:
            self.next_id = raw["next_id"]
            self.tasks = [Task(**t) for t in raw["tasks"]]
        except (KeyError, TypeError) as e:
            raise StoreError(f"{path} is not a valid task file: {e}") from e

    def save(self) -> None:
        data = {"version": 1, "next_id": self.next_id, "tasks": [t.to_json() for t in self.tasks]}
        self.path.parent.mkdir(parents=True, exist_ok=True)
        tmp = self.path.with_suffix(".json.tmp")
        tmp.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        tmp.replace(self.path)  # atomic rename, same trick as the Rust version

    def find(self, id: int) -> Task:
        for t in self.tasks:
            if t.id == id:
                return t
        raise StoreError(f"no task with id {id}")

    def add(self, title: str, priority: str, due: date | None, tags: list[str]) -> Task:
        title = title.strip()
        if not title:
            raise StoreError("a task needs a title")
        task = Task(
            id=self.next_id,
            title=title,
            priority=priority,
            due=due.isoformat() if due else None,
            tags=sorted({t.strip().lower() for t in tags}),
            created=today().isoformat(),
        )
        self.next_id += 1
        self.tasks.append(task)
        return task

    def remove(self, id: int) -> Task:
        task = self.find(id)
        self.tasks.remove(task)
        return task

    def clear_done(self) -> int:
        before = len(self.tasks)
        self.tasks = [t for t in self.tasks if not t.done]
        return before - len(self.tasks)


def sort_key(t: Task) -> tuple[bool, int, str, int, int]:
    has_due = 0 if t.due else 1
    return (t.done, has_due, t.due or "", -PRIORITIES[t.priority], t.id)


def print_table(tasks: list[Task], on: date) -> None:
    if not tasks:
        print("Nothing to do. Enjoy it.")
        return
    width = max(5, *(len(t.title) for t in tasks))
    print(f"{'ID':>3}  {'':<4} {'PRIORITY':<8} {'DUE':<11} {'TITLE':<{width}}  TAGS")
    for t in tasks:
        check = "[x]" if t.done else "[ ]"
        due = "-" if t.due is None else (f"{t.due}!" if t.is_overdue(on) else t.due)
        tags = " ".join(f"#{tag}" for tag in t.tags)
        print(f"{t.id:>3}  {check:<4} {t.priority:<8} {due:<11} {t.title:<{width}}  {tags}".rstrip())


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(prog="tasks", description="A to-do list for your terminal.")
    p.add_argument("-f", "--file", type=Path, default=None, help="task file [default: ~/.tasks.json]")
    sub = p.add_subparsers(dest="command", required=True)

    add = sub.add_parser("add", help="add a new task")
    add.add_argument("title", nargs="+")
    add.add_argument("-p", "--priority", type=parse_priority, default="medium")
    add.add_argument("-d", "--due", type=parse_date)
    add.add_argument("-t", "--tag", dest="tags", action="append", default=[])

    ls = sub.add_parser("list", aliases=["ls"], help="show tasks")
    ls.add_argument("-a", "--all", action="store_true")
    ls.add_argument("-t", "--tag")
    ls.add_argument("-p", "--priority", type=parse_priority)

    for name, help_text in [("done", "mark finished"), ("undo", "reopen"), ("rm", "delete")]:
        sub.add_parser(name, help=help_text).add_argument("id", type=int)
    sub.add_parser("clear", help="delete all finished tasks")
    sub.add_parser("stats", help="summary counts")
    return p


def run(args: argparse.Namespace) -> None:
    path = args.file or Path(os.environ.get("TASKS_FILE") or Path.home() / ".tasks.json")
    store = Store(Path(path))
    on = today()

    match args.command:
        case "add":
            task = store.add(" ".join(args.title), args.priority, args.due, args.tags)
            print(f"Added #{task.id}: {task.title}")
            store.save()
        case "list" | "ls":
            shown = [
                t
                for t in store.tasks
                if (args.all or not t.done)
                and (args.tag is None or t.has_tag(args.tag))
                and (args.priority is None or t.priority == args.priority)
            ]
            print_table(sorted(shown, key=sort_key), on)
        case "done" | "undo":
            task = store.find(args.id)
            task.done = args.command == "done"
            print(f"{'Done' if task.done else 'Reopened'} #{task.id}: {task.title}")
            store.save()
        case "rm":
            print(f"Removed #{args.id}: {store.remove(args.id).title}")
            store.save()
        case "clear":
            n = store.clear_done()
            print(f"Cleared {n} finished task{'' if n == 1 else 's'}")
            store.save()
        case "stats":
            done = sum(t.done for t in store.tasks)
            overdue = sum(t.is_overdue(on) for t in store.tasks)
            total = len(store.tasks)
            print(f"{total} tasks: {done} done, {total - done} open, {overdue} overdue")
            for p in ("high", "medium", "low"):
                n = sum(1 for t in store.tasks if not t.done and t.priority == p)
                print(f"  {p:<7} {n} open")
            print(f"file: {store.path}")


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    try:
        run(args)
    except StoreError as e:
        print(f"error: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
