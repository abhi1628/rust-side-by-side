//! Lesson 08: enums that carry data, and Option instead of None.

/// Each variant can hold different data. Python needs a class hierarchy or a
/// tagged dict to express this.
#[derive(Debug)]
enum Payment {
    Cash,
    Upi { vpa: String },
    Card { last4: u16, network: Network },
}

#[derive(Debug, Clone, Copy)]
enum Network {
    Visa,
    RuPay,
}

impl Payment {
    fn describe(&self) -> String {
        match self {
            Payment::Cash => String::from("cash"),
            Payment::Upi { vpa } => format!("UPI to {vpa}"),
            Payment::Card { last4, network } => format!("{network:?} card ending {last4:04}"),
        }
    }

    fn fee_percent(&self) -> f64 {
        match self {
            Payment::Cash | Payment::Upi { .. } => 0.0,
            Payment::Card { network: Network::RuPay, .. } => 0.5,
            Payment::Card { network: Network::Visa, .. } => 1.8,
        }
    }
}

struct User {
    id: u32,
    name: String,
    email: Option<String>, // maybe there, maybe not, and the type says so
}

fn find_user(users: &[User], id: u32) -> Option<&User> {
    users.iter().find(|u| u.id == id)
}

fn main() {
    let payments = [
        Payment::Cash,
        Payment::Upi { vpa: String::from("asha@okbank") },
        Payment::Card { last4: 4242, network: Network::Visa },
        Payment::Card { last4: 7, network: Network::RuPay },
    ];
    for p in &payments {
        println!("{:<28} fee {:.1}%", p.describe(), p.fee_percent());
    }

    let users = vec![
        User { id: 1, name: String::from("Asha"), email: Some(String::from("asha@example.com")) },
        User { id: 2, name: String::from("Ravi"), email: None },
    ];

    // Option forces you to handle "not found" before you touch the value.
    for id in [1, 2, 3] {
        match find_user(&users, id) {
            Some(user) => {
                // `as_deref` turns Option<String> into Option<&str>.
                let email = user.email.as_deref().unwrap_or("(no email)");
                println!("#{id}: {} <{email}>", user.name);
            }
            None => println!("#{id}: no such user"),
        }
    }

    // `if let` when you only care about one case.
    if let Some(user) = find_user(&users, 2) {
        println!("found {} with if-let", user.name);
    }

    // Option has map/and_then/unwrap_or, so you rarely need a full match.
    let name_len = find_user(&users, 3).map_or(0, |u| u.name.len());
    println!("name length of #3: {name_len}");
}
