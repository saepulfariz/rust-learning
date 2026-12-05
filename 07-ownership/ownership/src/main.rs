fn main() {
    println!("=== 1. Move Ownership ===");
    let s1 = String::from("hello");
    let s2 = s1;
    println!("s2: {}", s2);
    // println!("s1: {}", s1); // Error: s1 sudah di-move ke s2

    println!("\n=== 2. Tipe Data dengan Trait Copy ===");
    let x = 10;
    let y = x;
    println!("x: {}", x);
    println!("y: {}", y);

    println!("\n=== 3. Ownership dalam Fungsi ===");
    let s = String::from("rust");
    ambil_ownership(s);
    // println!("{}", s); // Error: ownership s sudah pindah ke ambil_ownership

    let angka = 5;
    cetak(angka);
    println!("Angka masih bisa digunakan: {}", angka);

    println!("\n=== 4. Ownership dan Return Value ===");
    let hasil = kembalikan_string();
    println!("Hasil: {}", hasil);
}

fn ambil_ownership(teks: String) {
    println!("String: {}", teks);
}

fn cetak(nilai: i32) {
    println!("Nilai: {}", nilai);
}

fn kembalikan_string() -> String {
    let teks = String::from("Rust Programming");

    teks
}
