fn main() {
    let factor = 10;
    let multiply = |x| x * factor;
    println!("5 * 10 = {}", multiply(5));

    // Menggunakan move untuk memindahkan ownership
    let nama = String::from("Rust");
    let tampilkan = move || {
        println!("Belajar {}", nama);
    };
    tampilkan();
}
