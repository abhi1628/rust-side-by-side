//! Lesson 13: lifetimes. Proving that every reference points at something alive.

/// Two inputs, one output reference. Which input does the output borrow from?
/// The `'a` says: the result lives no longer than the shorter of `a` and `b`.
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// One input reference, so the compiler infers the lifetime (elision).
/// You only write lifetimes when it's genuinely ambiguous.
fn domain(email: &str) -> Option<&str> {
    email.split_once('@').map(|(_, d)| d)
}

/// A struct that borrows text instead of copying it.
/// The `'a` means: a `Highlight` can't outlive the text it points into.
#[derive(Debug)]
struct Highlight<'a> {
    line_no: usize,
    text: &'a str,
}

fn find_highlights<'a>(doc: &'a str, needle: &str) -> Vec<Highlight<'a>> {
    doc.lines()
        .enumerate()
        .filter(|(_, line)| line.contains(needle))
        .map(|(i, line)| Highlight { line_no: i + 1, text: line.trim() })
        .collect()
}

/// `'static` means "lives for the whole program", e.g. string literals.
fn status_text(code: u16) -> &'static str {
    match code {
        200 => "OK",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "Unknown",
    }
}

fn main() {
    let a = String::from("ownership");
    let result;
    {
        let b = String::from("borrowing");
        // Fine: we use `longest`'s result while both a and b are alive.
        println!("longest: {}", longest(&a, &b));
        result = longest(&a, "rust");
    }
    println!("longest with a literal: {result}");

    println!("domain: {:?}", domain("asha@iitb.ac.in"));

    let doc = String::from(
        "Rust has no garbage collector.\n\
         Every value has one owner, and its owner decides when memory is freed.\n\
         Borrowing lets you use data without owning it.\n\
         Lifetimes prove that borrowed data is still alive.",
    );
    // No line is copied. Each Highlight points straight into `doc`.
    for h in find_highlights(&doc, "own") {
        println!("  line {}: {}", h.line_no, h.text);
    }

    for code in [200, 404, 418] {
        println!("{code} {}", status_text(code));
    }
}
