//! Lesson 05: ownership. Every value has exactly one owner.

/// Takes ownership of `items`. When this function ends, the Vec is freed.
#[allow(clippy::needless_pass_by_value)] // taking ownership is the point here
fn consume(items: Vec<String>) -> usize {
    items.len()
}

/// Takes ownership, changes the value, and hands ownership back.
fn add_item(mut items: Vec<String>, item: &str) -> Vec<String> {
    items.push(item.to_string());
    items
}

struct Noisy(&'static str);

impl Drop for Noisy {
    // Runs the moment the owner goes away. No garbage collector involved.
    fn drop(&mut self) {
        println!("  dropping {}", self.0);
    }
}

#[allow(clippy::many_single_char_names)] // short names keep the examples readable
fn main() {
    // 1. Assignment moves heap data. `a` is no longer usable after this.
    let a = vec![String::from("milk"), String::from("eggs")];
    let b = a;
    // println!("{a:?}"); // error[E0382]: borrow of moved value: `a`
    println!("b = {b:?}");

    // 2. If you want two independent copies, say so.
    let c = b.clone();
    let c = add_item(c, "bread");
    println!("b = {b:?}");
    println!("c = {c:?}");

    // 3. Passing to a function is also a move.
    let n = consume(c);
    println!("consumed {n} items");
    // println!("{c:?}"); // error: c was moved into consume()

    // 4. Small fixed-size types are `Copy`: they're duplicated, not moved.
    let x = 5;
    let y = x;
    println!("x={x} y={y} (integers are Copy)");

    // 5. Values are freed deterministically at the end of their scope.
    println!("entering scope");
    {
        let _first = Noisy("first");
        let _second = Noisy("second");
        println!("  inside scope");
    } // dropped here, in reverse order
    println!("left scope");
}
