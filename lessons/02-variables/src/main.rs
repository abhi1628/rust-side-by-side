//! Lesson 02: variables, mutability, and types.

const MAX_LEVEL: u8 = 100; // constants need a type, always

fn main() {
    // Immutable by default. This is the single biggest habit change from Python.
    let score = 10;
    // score = 20; // error[E0384]: cannot assign twice to immutable variable

    // Opt in to change with `mut`.
    let mut lives = 3;
    lives -= 1;
    println!("score={score}, lives={lives}");

    // Shadowing: a *new* variable with the same name. Handy for parsing,
    // because the type is allowed to change.
    let level = "42";
    let level: u8 = level.parse().expect("level should be a number");
    println!("level {level} of {MAX_LEVEL}");

    // The common scalar types. Python has int, float, bool, str. Rust makes
    // you pick a size, which is also a promise about memory.
    let small: u8 = 255; // 0..=255
    let big: i64 = -9_000_000_000;
    let ratio: f64 = 0.1 + 0.2; // same IEEE 754 floats as Python
    let ok: bool = true;
    let letter: char = 'é'; // a char is a Unicode scalar value, 4 bytes
    println!("{small} {big} {ratio} {ok} {letter}");

    // Python ints never overflow. Rust ints do, and Rust makes you choose
    // what should happen when they would.
    println!("checked:    {:?}", small.checked_add(1)); // None
    println!("wrapping:   {}", small.wrapping_add(1)); // 0
    println!("saturating: {}", small.saturating_add(1)); // 255

    // No implicit conversions, even "safe" ones. You say `as` or `from`.
    let total = f64::from(lives) * 1.5;
    println!("total = {total}");

    // Integer division truncates toward zero, like C. Python's // floors.
    println!("-7 / 2 = {}   -7 % 2 = {}", -7 / 2, -7 % 2);
    println!("floor div: {}", (-7_i32).div_euclid(2));
}
