fn main() {
    println!("=== 1. Immutable Reference ===");
    let s1 = String::from("hello");
    cetak(&s1);
    println!("Masih bisa menggunakan s1: {}", s1);

    println!("\n=== 2. Mutable Reference ===");
    let mut s = String::from("hello");
    ubah(&mut s);
    println!("Setelah diubah: {}", s);

    println!("\n=== 3. Aturan Borrowing ===");
    let data = String::from("data");
    let r1 = &data;
    let r2 = &data;
    println!("Multiple immutable refs: {}, {}", r1, r2);

    println!("\n=== 4. Mengatasi Dangling Reference ===");
    let hasil = buat_string();
    println!("Hasil: {}", hasil);
}

fn cetak(s: &String) {
    println!("Isi: {}", s);
}

fn ubah(teks: &mut String) {
    teks.push_str(" world");
}

fn buat_string() -> String {
    let s = String::from("halo");
    s
}
