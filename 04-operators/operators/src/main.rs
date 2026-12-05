fn main() {
    println!("=== 1. Operator Aritmatika ===");
    let a = 10;
    let b = 3;
    println!("Penjumlahan: {}", a + b);
    println!("Pengurangan: {}", a - b);
    println!("Perkalian: {}", a * b);
    println!("Pembagian: {}", a / b);
    println!("Modulo: {}", a % b);

    println!("\n=== 2. Operator Perbandingan ===");
    let x = 5;
    let y = 10;
    println!("x == y: {}", x == y);
    println!("x != y: {}", x != y);
    println!("x < y: {}", x < y);
    println!("x > y: {}", x > y);
    println!("x <= y: {}", x <= y);
    println!("x >= y: {}", x >= y);

    println!("\n=== 3. Operator Logika ===");
    let cond_a = true;
    let cond_b = false;
    println!("AND: {}", cond_a && cond_b);
    println!("OR: {}", cond_a || cond_b);
    println!("NOT: {}", !cond_a);

    println!("\n=== 4. Operator Penugasan ===");
    let mut val = 5;
    val += 3;
    val *= 2;
    println!("Nilai val: {}", val);

    println!("\n=== 5. Operator Bitwise ===");
    let bit_a = 0b1010; // 10
    let bit_b = 0b1100; // 12
    println!("AND: {:b}", bit_a & bit_b);
    println!("OR: {:b}", bit_a | bit_b);
    println!("XOR: {:b}", bit_a ^ bit_b);
    println!("Shift Left: {:b}", bit_a << 1);
    println!("Shift Right: {:b}", bit_b >> 2);

    println!("\n=== 6. Operator Range ===");
    for i in 1..5 {
        println!("Eksklusif: {}", i);
    }
    for i in 1..=5 {
        println!("Inklusif: {}", i);
    }
}
