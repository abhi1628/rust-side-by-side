//! Lesson 04: functions. Types in, types out, last expression is the result.

/// Area of a rectangle. Every parameter needs a type, and so does the result.
fn area(width: f64, height: f64) -> f64 {
    width * height // no semicolon: this expression is the return value
}

/// Early returns still use `return`.
fn safe_divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        return None;
    }
    Some(a / b)
}

/// Returning several values: use a tuple, same idea as Python.
fn min_max(values: &[i32]) -> (i32, i32) {
    let mut lo = values[0];
    let mut hi = values[0];
    for &v in values {
        lo = lo.min(v);
        hi = hi.max(v);
    }
    (lo, hi)
}

/// Rust has no default arguments. The common substitute is an Option.
fn greet(name: &str, greeting: Option<&str>) -> String {
    let greeting = greeting.unwrap_or("Hello");
    format!("{greeting}, {name}!")
}

/// A function that returns nothing returns `()`, the "unit" type.
/// Think of it as Python's None, except you can't forget to handle it.
fn log(message: &str) {
    println!("[log] {message}");
}

/// Functions are values too. `fn(i32) -> i32` is a function-pointer type.
fn apply_twice(f: fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn add_three(x: i32) -> i32 {
    x + 3
}

fn main() {
    println!("area = {}", area(3.0, 4.5));
    println!("10 / 4 = {:?}", safe_divide(10.0, 4.0));
    println!("10 / 0 = {:?}", safe_divide(10.0, 0.0));

    let (lo, hi) = min_max(&[7, -2, 19, 4]);
    println!("min={lo} max={hi}");

    println!("{}", greet("Ada", None));
    println!("{}", greet("Linus", Some("Hey")));

    log("functions done");

    println!("apply_twice(add_three, 10) = {}", apply_twice(add_three, 10));
}
