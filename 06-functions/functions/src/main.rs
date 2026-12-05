fn main() {
    println!("=== 1. Fungsi Sederhana ===");
    say_hello();

    println!("\n=== 2. Fungsi dengan Parameter ===");
    greet("Andi");
    greet("Budi");

    println!("\n=== 3. Fungsi dengan Return Value ===");
    let hasil_tambah = tambah(5, 7);
    println!("Hasil penjumlahan: {}", hasil_tambah);

    println!("\n=== 4. Menggunakan Keyword return ===");
    let hasil_bagi = bagi(10, 0);
    println!("Hasil (10 / 0): {}", hasil_bagi);
    println!("Hasil (10 / 2): {}", bagi(10, 2));

    println!("\n=== 5. Fungsi dengan Beberapa Parameter ===");
    let luas = hitung_luas(5, 10);
    println!("Luas persegi panjang: {}", luas);

    println!("\n=== 6. Fungsi dengan Option Parameter ===");
    ucapan(Some("Alice"));
    ucapan(None);

    println!("\n=== 7. Fungsi dengan Beberapa Option Parameter ===");
    create_user(Some("Andi"), Some(25), Some("Jakarta"));
    create_user(Some("Budi"), None, None);
    create_user(None, Some(30), None);
    create_user(None, None, None);
}

fn say_hello() {
    println!("Halo, selamat belajar Rust!");
}

fn greet(name: &str) {
    println!("Halo, {}!", name);
}

fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

fn bagi(a: i32, b: i32) -> i32 {
    if b == 0 {
        return 0;
    }

    a / b
}

fn hitung_luas(panjang: i32, lebar: i32) -> i32 {
    panjang * lebar
}

fn ucapan(name: Option<&str>) {
    let name = name.unwrap_or("Guest");

    println!("Hello, {}!", name);
}

fn create_user(name: Option<&str>, age: Option<u8>, city: Option<&str>) {
    let name = name.unwrap_or("Guest");
    let age = age.unwrap_or(18);
    let city = city.unwrap_or("Unknown");

    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("City: {}", city);
}
