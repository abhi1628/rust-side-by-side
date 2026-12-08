# Contributing

Thanks for wanting to help. A few things keep this repo useful:

**Every Rust program has a Python twin.** If you change one, change the other so they still produce the same output. If you add a lesson, add both files and a README with the same sections as the others (what's different, where Python would bite you, try this).

**Compiler errors in READMEs are real.** If you add or change a "where Python would bite you" example, compile the broken Rust snippet and paste what `rustc` actually prints. Trim it if it's long, but don't invent it.

**Keep it readable.** This is a teaching repo. A clear loop beats a clever one-liner. If you're optimising something, say in a comment what you did and why.

**Before opening a PR:**

```bash
cargo fmt --all
cargo clippy --workspace --all-targets   # should print no warnings
cargo test --workspace
ruff format . && ruff check .
python3 -m pytest projects/
```

CI runs the same checks.

**Good first contributions:**

- A better "where Python would bite you" example for any lesson
- Exercises with solutions (put solutions in a `solutions/` folder inside the lesson)
- Translating lesson READMEs (add `README.hi.md`, `README.es.md` and so on next to the English one)
- Anything from a project's "Take it further" list

If you're unsure whether something fits, open an issue first and ask. I'd rather talk about it than have you waste an evening.
