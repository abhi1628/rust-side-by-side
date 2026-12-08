//! Lesson 01: hello, and what Cargo is doing for you.
//!
//! Run with: cargo run -p l01-hello -- Ada

use std::env;

fn main() {
    // `env::args()` is Python's `sys.argv`. The first item is the program path,
    // so we skip it. `nth(1)` returns an Option<String>: maybe a name, maybe not.
    let name = env::args().nth(1).unwrap_or_else(|| String::from("world"));

    println!("Hello, {name}!");

    // `println!` ends with `!` because it is a macro, not a function.
    // Macros run at compile time, which is how Rust checks the format string
    // against the arguments before your program ever starts.
    let lang = "Rust";
    let year = 2015;
    println!("{lang} hit 1.0 in {year}, and the compiler already checked this line.");

    // Debug formatting, roughly Python's repr().
    println!("{name:?} has {} bytes", name.len());
}
