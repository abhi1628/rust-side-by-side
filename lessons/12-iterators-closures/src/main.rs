//! Lesson 12: iterators and closures. Python's comprehensions, but lazier
//! and usually just as fast as a hand-written loop.

#[derive(Debug)]
struct Student {
    name: &'static str,
    marks: u32,
    branch: &'static str,
}

fn main() {
    let students = [
        Student { name: "Asha", marks: 91, branch: "CSE" },
        Student { name: "Ravi", marks: 58, branch: "ECE" },
        Student { name: "Meera", marks: 76, branch: "CSE" },
        Student { name: "Kabir", marks: 84, branch: "ME" },
        Student { name: "Zoya", marks: 39, branch: "ECE" },
    ];

    // map/filter/collect: [s.name for s in students if s.marks >= 60]
    let passed: Vec<&str> = students.iter().filter(|s| s.marks >= 60).map(|s| s.name).collect();
    println!("passed: {passed:?}");

    // sum, count, max_by_key, average
    let total: u32 = students.iter().map(|s| s.marks).sum();
    let avg = f64::from(total) / students.len() as f64;
    let topper = students.iter().max_by_key(|s| s.marks).map(|s| s.name);
    println!("average {avg:.1}, topper {topper:?}");

    // Closures capture variables from their environment.
    let cutoff = 75;
    let is_distinction = |s: &&Student| s.marks >= cutoff;
    let distinctions = students.iter().filter(is_distinction).count();
    println!("{distinctions} distinctions (cutoff {cutoff})");

    // any / all / position
    println!(
        "any CSE failed? {}  all above 30? {}  first ECE at index {:?}",
        students.iter().any(|s| s.branch == "CSE" && s.marks < 60),
        students.iter().all(|s| s.marks > 30),
        students.iter().position(|s| s.branch == "ECE"),
    );

    // enumerate + zip
    let ranks = ["gold", "silver", "bronze"];
    let mut sorted: Vec<&Student> = students.iter().collect();
    sorted.sort_by_key(|s| std::cmp::Reverse(s.marks)); // highest first
    for (i, (s, medal)) in sorted.iter().zip(ranks).enumerate() {
        println!("  {}. {} ({}) - {medal}", i + 1, s.name, s.marks);
    }

    // windows: compare each element with the next. No index juggling.
    let weekly_scores = [62, 70, 68, 81, 90];
    let improvements: Vec<i32> = weekly_scores.windows(2).map(|w| w[1] - w[0]).collect();
    println!("week-on-week change: {improvements:?}");

    // Laziness: nothing runs until something consumes the iterator.
    // This walks the infinite range only until it finds 3 matches.
    let first_three: Vec<u64> = (1..).map(|n: u64| n * n).filter(|n| n % 7 == 1).take(3).collect();
    println!("first three squares that are 1 mod 7: {first_three:?}");

    // fold is reduce.
    let csv = students.iter().fold(String::new(), |mut acc, s| {
        if !acc.is_empty() {
            acc.push(',');
        }
        acc.push_str(s.name);
        acc
    });
    println!("csv: {csv}");

    // A closure that mutates captured state must be `mut`.
    let mut calls = 0;
    let mut counter = || {
        calls += 1;
        calls
    };
    counter();
    counter();
    println!("closure was called {} times", counter());
}
