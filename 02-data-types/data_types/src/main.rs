fn main() {
    println!("=== 1. Integer ===");
    let temperature: i32 = -42;
    let total_users: u32 = 100;
    println!("Temperature: {}", temperature);
    println!("Total users: {}", total_users);

    println!("\n=== 2. Floating-Point ===");
    let pi: f64 = 3.14159;
    let price: f32 = 19.99;
    println!("Pi: {}", pi);
    println!("Price: {}", price);

    println!("\n=== 3. Boolean ===");
    let is_active: bool = true;
    let is_admin: bool = false;
    println!("Active: {}", is_active);
    println!("Admin: {}", is_admin);

    println!("\n=== 4. Character ===");
    let letter: char = 'A';
    let symbol: char = '★';
    let emoji: char = '😎';
    println!("Letter: {}", letter);
    println!("Symbol: {}", symbol);
    println!("Emoji: {}", emoji);

    println!("\n=== 5. Tuple ===");
    let person: (&str, i32, bool) = ("Andi", 25, true);
    println!("Name: {}", person.0);
    println!("Age: {}", person.1);
    println!("Active: {}", person.2);

    let (name, age, active) = person;
    println!("Destructured -> Name: {}, Age: {}, Active: {}", name, age, active);

    println!("\n=== 6. Array ===");
    let numbers: [i32; 3] = [10, 20, 30];
    println!("First: {}, Second: {}, Third: {}", numbers[0], numbers[1], numbers[2]);
    let scores = [0; 5];
    println!("Scores: {:?}", scores);

    println!("\n=== 7. Type Inference ===");
    let inferred_age = 25;
    let inferred_pi = 3.14;
    let username = "rustacean";
    println!("Age: {}, Pi: {}, Username: {}", inferred_age, inferred_pi, username);

    println!("\n=== 8. Type Casting ===");
    let number: i32 = 10;
    let decimal: f64 = number as f64;
    println!("Integer: {}, Floating-point: {}", number, decimal);
}
