fn main() {
    let language = "Rust";
    let lesson = 1;
    println!("Welcome to {language}, lesson {lesson}!");

    let mut score = 10;
    score += 5;
    println!("Score: {score}");

    // Debug printing with {:?} works on many types (like JSON.stringify for quick looks)
    let info = (lesson, "variables", 99.5);
    println!("Debug view: {:?}", info);

    // 🔨 STEP 2: Uncomment the two lines below, then Run again
    // let lives = 3;
    // lives = 2;
}
