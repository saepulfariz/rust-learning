fn main() {
    println!("=== 1. Closure Sederhana ===");
    let tambah = |a: i32, b: i32| -> i32 { a + b };
    println!("Hasil: {}", tambah(2, 3));

    println!("\n=== 2. Closure dengan Type Inference ===");
    let kali = |x, y| x * y;
    println!("3 * 4 = {}", kali(3, 4));

    println!("\n=== 3. Menangkap Variabel dari Scope Luar ===");
    let factor = 10;
    let multiply = |x| x * factor;
    println!("5 * 10 = {}", multiply(5));

    let nama = String::from("Rust");
    let tampilkan = move || {
        println!("Belajar {}", nama);
    };
    tampilkan();

    println!("\n=== 4. Closure dan Iterator ===");
    let angka = vec![1, 2, 3, 4, 5];
    let hasil: Vec<i32> = angka.iter().map(|x| x * 2).filter(|x| *x > 5).collect();
    println!("Hasil: {:?}", hasil);

    println!("\n=== 5. Closure dengan Return Value Kompleks ===");
    let buat_pair = |a, b| (a, b);
    let pair = buat_pair(1, "Rust");
    println!("Pair: {:?}", pair);

    println!("\n=== 6. Menyimpan Closure dalam Vector ===");
    let operasi: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|x| x + 1),
        Box::new(|x| x * 2),
    ];
    for fungsi in operasi {
        println!("{}", fungsi(5));
    }
}
