//! Lesson 14: Box, Rc and RefCell. Heap allocation and shared ownership
//! when the one-owner rule is too strict.

use std::cell::RefCell;
use std::rc::Rc;

/// An arithmetic expression tree. `Expr` contains `Expr`, so its size would be
/// infinite. `Box` puts the child on the heap and stores a pointer instead.
#[derive(Debug)]
enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
}

impl Expr {
    fn eval(&self) -> f64 {
        match self {
            Expr::Num(n) => *n,
            Expr::Add(a, b) => a.eval() + b.eval(),
            Expr::Mul(a, b) => a.eval() * b.eval(),
            Expr::Neg(e) => -e.eval(),
        }
    }

    fn show(&self) -> String {
        match self {
            Expr::Num(n) => n.to_string(),
            Expr::Add(a, b) => format!("({} + {})", a.show(), b.show()),
            Expr::Mul(a, b) => format!("{} * {}", a.show(), b.show()),
            Expr::Neg(e) => format!("-{}", e.show()),
        }
    }
}

/// Shorthand so the tree in `main` stays readable.
#[allow(clippy::unnecessary_box_returns)]
fn num(n: f64) -> Box<Expr> {
    Box::new(Expr::Num(n))
}

/// A shared shopping cart that several "tabs" can see and change.
/// `Rc` = many owners (reference counted, single thread).
/// `RefCell` = mutation checked at runtime instead of compile time.
type SharedCart = Rc<RefCell<Vec<String>>>;

struct Tab {
    name: &'static str,
    cart: SharedCart,
}

impl Tab {
    fn add(&self, item: &str) {
        // borrow_mut() panics if someone else is borrowing right now.
        self.cart.borrow_mut().push(format!("{item} (from {})", self.name));
    }
}

fn main() {
    // (2 + 3) * -4
    let expr = Expr::Mul(Box::new(Expr::Add(num(2.0), num(3.0))), Box::new(Expr::Neg(num(4.0))));
    println!("{} = {}", expr.show(), expr.eval());

    let cart: SharedCart = Rc::new(RefCell::new(Vec::new()));
    let phone = Tab { name: "phone", cart: Rc::clone(&cart) };
    let laptop = Tab { name: "laptop", cart: Rc::clone(&cart) };

    phone.add("headphones");
    laptop.add("charger");
    phone.add("case");

    println!("owners of the cart: {}", Rc::strong_count(&cart));
    for item in cart.borrow().iter() {
        println!("  - {item}");
    }

    drop(phone);
    drop(laptop);
    println!("owners after closing both tabs: {}", Rc::strong_count(&cart));

    // A 3x3 grid. vec![row; 3] clones the row three times: three independent rows.
    let mut grid = vec![vec![0_u8; 3]; 3];
    grid[0][0] = 1;
    println!("grid: {grid:?}");
}
