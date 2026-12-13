use std::collections::{HashMap, HashSet};

fn main() {
    println!("=== 1. Vector ===");
    let mut angka: Vec<i32> = Vec::new();
    angka.push(10);
    angka.push(20);
    angka.push(30);
    println!("Data angka: {:?}", angka);

    match angka.get(5) {
        Some(nilai) => println!("Nilai indeks 5: {}", nilai),
        None => println!("Indeks 5 tidak ditemukan"),
    }

    for nilai in &angka {
        println!("Iterasi vector: {}", nilai);
    }

    println!("\n=== 2. HashMap ===");
    let mut nilai_siswa = HashMap::new();
    nilai_siswa.insert("Andi", 80);
    nilai_siswa.insert("Budi", 85);
    nilai_siswa.insert("Citra", 95);
    nilai_siswa.insert("Andi", 90); // Memperbarui nilai Andi

    if let Some(skor) = nilai_siswa.get("Andi") {
        println!("Nilai Andi: {}", skor);
    }

    for (nama, skor) in &nilai_siswa {
        println!("{} memperoleh nilai {}", nama, skor);
    }

    println!("\n=== 3. HashSet ===");
    let mut buah = HashSet::new();
    buah.insert("Apel");
    buah.insert("Jeruk");
    buah.insert("Mangga");
    buah.insert("Apel"); // Duplikat diabaikan

    println!("Jumlah data unik: {}", buah.len());
    if buah.contains("Jeruk") {
        println!("Jeruk tersedia");
    }
    buah.remove("Jeruk");
    println!("Setelah menghapus Jeruk: {:?}", buah);
}
