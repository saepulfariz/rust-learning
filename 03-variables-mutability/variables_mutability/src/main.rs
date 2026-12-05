const MAX_POINTS: u32 = 100_000;

fn main() {
    println!("=== 1. Variable ===");
    let name = "Rust";
    println!("Hello, {}", name);

    println!("\n=== 2. Immutable Variable ===");
    let x = 10;
    println!("x (immutable): {}", x);
    // x = 20; // Error: variabel immutable tidak dapat diubah

    println!("\n=== 3. Mutable Variable ===");
    let mut counter = 0;
    counter = counter + 1;
    println!("Counter: {}", counter);

    println!("\n=== 4. Constant ===");
    println!("Max: {}", MAX_POINTS);

    println!("\n=== 5. Shadowing ===");
    let y = 5;
    let y = y + 1;
    let y = y * 2;
    println!("Nilai y: {}", y);

    println!("\n=== 6. Shadowing dengan Perubahan Tipe Data ===");
    let value = "Rust";
    let value = value.len();
    println!("Panjang teks: {}", value);
}
