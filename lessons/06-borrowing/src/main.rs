//! Lesson 06: borrowing. Use a value without taking ownership of it.

/// `&[i32]` is a shared borrow of a slice: read-only access.
/// Accepting a slice instead of `&Vec<i32>` lets callers pass arrays too.
fn average(scores: &[i32]) -> f64 {
    if scores.is_empty() {
        return 0.0;
    }
    let sum: i32 = scores.iter().sum();
    f64::from(sum) / scores.len() as f64
}

/// `&mut Vec<i32>` is an exclusive borrow: we may change it, nobody else may
/// even look at it while we do.
fn curve(scores: &mut Vec<i32>, bonus: i32) {
    for s in scores.iter_mut() {
        *s = (*s + bonus).min(100);
    }
    scores.push(100); // the teacher's own score, why not
}

/// `&str` borrows part (or all) of a String without copying it.
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

fn main() {
    let mut scores = vec![72, 88, 95, 61];

    // Many shared borrows at the same time: fine.
    let r1 = &scores;
    let r2 = &scores;
    println!("avg = {:.1} (len via r2: {})", average(r1), r2.len());

    // One mutable borrow, and only after the shared ones are done.
    curve(&mut scores, 5);
    println!("after curve: {scores:?}, avg = {:.1}", average(&scores));

    // Removing items while looping is the classic trap. `retain` does it safely.
    scores.retain(|&s| s >= 70);
    println!("passing only: {scores:?}");

    let sentence = String::from("borrow checker says hi");
    let word = first_word(&sentence);
    println!("first word: {word:?}");

    // Slices of arrays work with the same function.
    let fixed = [50, 60, 70];
    println!("fixed avg = {:.1}", average(&fixed[1..]));
}
