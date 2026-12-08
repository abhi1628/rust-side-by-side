//! Lesson 03: control flow. `if`, `match` and `loop` are expressions here.

fn grade(score: u32) -> char {
    // `match` must cover every possible value. Ranges make that easy.
    match score {
        90..=100 => 'A',
        80..=89 => 'B',
        70..=79 => 'C',
        60..=69 => 'D',
        0..=59 => 'F',
        _ => '?', // anything above 100
    }
}

fn main() {
    // `if` returns a value, so there's no separate ternary operator.
    let temperature = 31;
    let advice = if temperature > 30 { "stay inside" } else { "go outside" };
    println!("{temperature}°C: {advice}");

    // `for` walks anything iterable. `1..=15` is inclusive, `1..16` is not.
    for n in 1..=15 {
        let line = match (n % 3, n % 5) {
            (0, 0) => String::from("FizzBuzz"),
            (0, _) => String::from("Fizz"),
            (_, 0) => String::from("Buzz"),
            _ => n.to_string(),
        };
        print!("{line} ");
    }
    println!();

    // `loop` is `while True`, but it can hand back a value through `break`.
    let mut attempts = 0;
    let first_square_over_200 = loop {
        attempts += 1;
        if attempts * attempts > 200 {
            break attempts * attempts;
        }
    };
    println!("first square over 200: {first_square_over_200} (after {attempts} tries)");

    // `while` works the way you'd expect.
    let mut countdown = 3;
    while countdown > 0 {
        print!("{countdown}... ");
        countdown -= 1;
    }
    println!("liftoff");

    // Labeled breaks get you out of nested loops without a flag variable.
    'search: for row in 0..5 {
        for col in 0..5 {
            if row * col == 6 {
                println!("found 6 at ({row}, {col})");
                break 'search;
            }
        }
    }

    for score in [95, 83, 71, 64, 12, 140] {
        print!("{score}->{} ", grade(score));
    }
    println!();
}
