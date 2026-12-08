//! Lesson 10: Vec, String, HashMap, HashSet, BTreeMap, VecDeque.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

const TEXT: &str = "the quick brown fox jumps over the lazy dog the fox sleeps";

fn main() {
    // --- Vec<T>: Python's list, but every element has the same type.
    let mut temps: Vec<f64> = vec![31.5, 29.0, 33.2];
    temps.push(35.1);
    temps.sort_by(f64::total_cmp); // floats need an explicit ordering (NaN!)
    println!("temps sorted: {temps:?}, hottest: {:?}", temps.last());
    // Indexing out of bounds panics. `.get()` returns an Option instead.
    println!("temps.get(10) = {:?}", temps.get(10));

    // --- String vs &str
    // String is an owned, growable buffer (like a list of bytes).
    // &str is a borrowed view into some UTF-8 text.
    let mut greeting = String::from("namaste");
    greeting.push_str(", world");
    let view: &str = &greeting[..7]; // byte range, must land on char boundaries
    println!("{greeting} / {view} / {}", greeting.to_uppercase());

    // --- HashMap: Python's dict. The entry API avoids double lookups.
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in TEXT.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    // HashMap order is random on purpose. Sort when you need stable output.
    let mut top: Vec<(&str, usize)> = counts.into_iter().collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("top 3 words: {:?}", &top[..3]);

    // --- BTreeMap: a dict that keeps keys sorted.
    let mut by_length: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
    for word in TEXT.split_whitespace().collect::<HashSet<_>>() {
        by_length.entry(word.len()).or_default().push(word);
    }
    for words in by_length.values_mut() {
        words.sort_unstable();
    }
    println!("words by length: {by_length:?}");

    // --- HashSet: Python's set.
    let a: HashSet<char> = "rust".chars().collect();
    let b: HashSet<char> = "python".chars().collect();
    let mut common: Vec<_> = a.intersection(&b).collect();
    common.sort_unstable();
    println!("letters in both 'rust' and 'python': {common:?}");

    // --- VecDeque: collections.deque, fast at both ends.
    let mut queue: VecDeque<&str> = VecDeque::from(["first", "second"]);
    queue.push_front("urgent");
    queue.push_back("last");
    while let Some(job) = queue.pop_front() {
        print!("{job} ");
    }
    println!();
}
