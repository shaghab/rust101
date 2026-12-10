const MAX_LEVEL: u32 = 100; // compile-time constant, SCREAMING_SNAKE_CASE

fn main() {
    // ---- Scalar types ----
    let age: u8 = 42;            // unsigned 8-bit: 0..=255
    let balance: i64 = -1_500;   // underscores for readability (like Java)
    let pi: f64 = 3.14159;
    let is_active: bool = true;
    let crab: char = '🦀';       // single quotes = char, double quotes = string
    println!("{age} | {balance} | {pi} | {is_active} | {crab}");

    // ---- Compound types ----
    let point: (i32, f64, &str) = (10, 2.5, "origin");
    let (x, y, label) = point;   // destructuring, just like JS
    println!("{label}: x={x}, y={y}, first item={}", point.0);

    let days: [&str; 3] = ["Mon", "Tue", "Wed"]; // fixed size of 3
    println!("{} is day 1 of {}", days[0], days.len());

    // ---- Integer vs float division ----
    println!("7 / 2 = {}", 7 / 2);
    println!("7.0 / 2.0 = {}", 7.0 / 2.0);

    // ---- Shadowing: same name, NEW variable, can change type ----
    let input = "42";                       // &str (e.g. from a form/JSON)
    let input: i32 = input.parse().unwrap(); // now an i32
    let input = input * 2;                  // new binding again
    println!("input is now {input}");

    println!("Max level: {MAX_LEVEL}");

    // 🔨 BREAK IT: uncomment ONE line at a time, Run, read the error, re-comment
    // let small: u8 = 256;
    // let a: i32 = 10; let b: i64 = a;
    // let ratio = 7 / 2.0;
    // let mut s = "42"; s = 42;
}
