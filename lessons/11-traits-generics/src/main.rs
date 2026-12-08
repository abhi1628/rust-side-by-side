//! Lesson 11: traits (shared behaviour) and generics (code over many types).

use std::f64::consts::PI;
use std::fmt::Display;

/// A trait is a set of methods a type promises to provide.
/// Closest Python idea: `typing.Protocol` or an abstract base class.
trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;

    /// Traits can ship default methods built on the required ones.
    fn describe(&self) -> String {
        format!("{} with area {:.2}", self.name(), self.area())
    }
}

struct Circle {
    radius: f64,
}

struct Rect {
    w: f64,
    h: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
    fn name(&self) -> String {
        format!("circle(r={})", self.radius)
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        self.w * self.h
    }
    fn name(&self) -> String {
        format!("rect({}x{})", self.w, self.h)
    }
    fn describe(&self) -> String {
        // Overriding a default method.
        let kind = if (self.w - self.h).abs() < f64::EPSILON { "square" } else { "rectangle" };
        format!("{kind} {}x{} with area {:.2}", self.w, self.h, self.area())
    }
}

/// Static dispatch: the compiler generates a copy of this function for each
/// concrete type it's called with. Zero runtime cost.
fn print_shape(shape: &impl Shape) {
    println!("  {}", shape.describe());
}

/// Dynamic dispatch: `dyn Shape` lets one Vec hold different types,
/// at the cost of a pointer lookup per call. This is how Python always works.
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

/// A generic function with a trait bound: works for any T that can be
/// compared and copied.
fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut iter = items.iter().copied();
    let first = iter.next()?;
    Some(iter.fold(first, |best, x| if x > best { x } else { best }))
}

/// A generic struct.
struct Labeled<T> {
    label: &'static str,
    value: T,
}

impl<T: Display> Labeled<T> {
    fn show(&self) -> String {
        format!("{} = {}", self.label, self.value)
    }
}

fn main() {
    println!("static dispatch:");
    print_shape(&Circle { radius: 1.5 });
    print_shape(&Rect { w: 2.0, h: 2.0 });

    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 1.0 }),
        Box::new(Rect { w: 3.0, h: 4.0 }),
        Box::new(Rect { w: 2.0, h: 5.0 }),
    ];
    println!("dynamic dispatch:");
    for s in &shapes {
        println!("  {}", s.describe());
    }
    println!("total area: {:.2}", total_area(&shapes));

    println!("largest i32: {:?}", largest(&[3, 9, -2, 7]));
    println!("largest f64: {:?}", largest(&[0.5, 2.25, 1.0]));
    println!("largest char: {:?}", largest(&['r', 'u', 's', 't']));
    println!("largest of nothing: {:?}", largest::<u8>(&[]));

    println!("{}", Labeled { label: "pi", value: PI }.show());
    println!("{}", Labeled { label: "lang", value: "Rust" }.show());
}
