//! Lesson 07: structs and methods. Rust's answer to classes (minus inheritance).

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
struct Account {
    owner: String,
    balance_paise: i64, // store money as integers. Always.
    history: Vec<i64>,
}

impl Account {
    /// An associated function, like a @classmethod or a constructor.
    /// `new` is a convention, not a keyword.
    fn new(owner: &str) -> Self {
        Self { owner: owner.to_string(), balance_paise: 0, history: Vec::new() }
    }

    /// `&mut self`: this method changes the account.
    fn deposit(&mut self, amount: i64) {
        self.balance_paise += amount;
        self.history.push(amount);
    }

    /// Returns a Result instead of raising. More on this in lesson 09.
    fn withdraw(&mut self, amount: i64) -> Result<(), String> {
        if amount > self.balance_paise {
            return Err(format!(
                "insufficient funds: have {}, need {}",
                rupees(self.balance_paise),
                rupees(amount)
            ));
        }
        self.balance_paise -= amount;
        self.history.push(-amount);
        Ok(())
    }

    /// `&self`: read-only.
    fn transactions(&self) -> usize {
        self.history.len()
    }
}

/// `Display` is Python's `__str__`. `#[derive(Debug)]` above gives us `__repr__`.
impl fmt::Display for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.owner, rupees(self.balance_paise))
    }
}

fn rupees(paise: i64) -> String {
    format!("₹{}.{:02}", paise / 100, paise % 100)
}

/// A tuple struct: a named wrapper with no field names.
/// The "newtype" pattern stops you mixing up two kinds of number.
#[derive(Debug, Clone, Copy)]
struct Celsius(f64);

fn main() {
    let mut acct = Account::new("Asha");
    acct.deposit(150_000);
    acct.deposit(25_050);

    if let Err(e) = acct.withdraw(500_000) {
        println!("withdraw failed: {e}");
    }
    acct.withdraw(10_000).expect("we have enough");

    println!("{acct}"); // Display
    println!("{} transactions", acct.transactions());

    let snapshot = acct.clone();
    acct.deposit(1);
    println!("snapshot == acct? {}", snapshot == acct);

    // {:#?} pretty-prints, handy while debugging.
    println!("{snapshot:#?}");

    let t = Celsius(36.6);
    println!("body temp {:.1}°C", t.0);
}
