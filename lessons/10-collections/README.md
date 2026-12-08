# 10 · Collections and strings

```bash
cargo run -p l10-collections
python3 lessons/10-collections/main.py
```

## The translation table

| Python | Rust | Notes |
|---|---|---|
| `list` | `Vec<T>` | One element type. Contiguous memory, no boxing. |
| `str` | `String` / `&str` | Owned buffer vs borrowed view. Both UTF-8. |
| `dict` | `HashMap<K, V>` | Random iteration order (Python keeps insertion order). |
| sorted dict | `BTreeMap<K, V>` | Keys always sorted. |
| `set` | `HashSet<T>` / `BTreeSet<T>` | |
| `collections.deque` | `VecDeque<T>` | |
| `collections.Counter` | `HashMap<T, usize>` + `entry` | |
| `defaultdict(list)` | `.entry(k).or_default()` | |
| `heapq` | `BinaryHeap<T>` | A max-heap. Wrap in `Reverse` for min. |

## What's actually different

**Two string types, and that's fine.** `String` owns its text and can grow. `&str` is a borrowed slice of someone else's text: a string literal, part of a `String`, a line of a file you've read into memory. Functions usually take `&str` (works with both) and return `String` (the caller gets to keep it). Once that clicks, the two types stop being annoying.

**You can't index a string by character.** `greeting[0]` doesn't compile. UTF-8 characters are 1 to 4 bytes, so "the 5th character" means scanning from the start. Rust won't hide an O(n) operation behind `[]`. Use `.chars().nth(4)` and accept that it's a scan.

**HashMap order is random, on purpose.** Python dicts remember insertion order since 3.7. Rust's `HashMap` doesn't, and it's seeded randomly to resist hash-flooding attacks. If you need order, use `BTreeMap` or sort the output (which is what I did for the word counts).

**`entry()` is one lookup, not two.** `*counts.entry(word).or_insert(0) += 1` finds the slot once. The Python equivalent `counts[w] = counts.get(w, 0) + 1` hashes `w` twice.

**Floats need care.** `temps.sort()` doesn't compile for `Vec<f64>` because NaN isn't equal to itself, so floats aren't totally ordered. `sort_by(f64::total_cmp)` says how you want NaN handled.

## Where Python would bite you

Floats as dictionary keys:

```python
prices = {0.3: "toffee"}
print(prices.get(0.1 + 0.2))  # None. 0.1 + 0.2 == 0.30000000000000004
```

No error, just a silent miss. Rust won't let `f64` be a `HashMap` key at all, because floats don't have a sane equality:

```text
error[E0599]: the method `insert` exists for struct `HashMap<f64, &str>`, but its trait bounds were not satisfied
 --> src/main.rs:4:12
  |
4 |     prices.insert(0.3, "toffee");
  |            ^^^^^^
  |
  = note: the following trait bounds were not satisfied:
          `f64: Eq`
          `f64: Hash`
```

The real fix, in both languages, is to key by integer paise or cents.

## Try this

1. Print `"héllo".len()` and `"héllo".chars().count()`. Explain the difference.
2. Use `BinaryHeap` to print the three hottest temperatures. (Hint: `f64` isn't `Ord` either. What could you store instead?)
