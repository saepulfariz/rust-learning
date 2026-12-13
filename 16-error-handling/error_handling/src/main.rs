use std::fs::File;
use std::io::{self, Read};

fn baca_file(path: &str) -> Result<String, io::Error> {
    let mut file = File::open(path)?;
    let mut isi = String::new();
    file.read_to_string(&mut isi)?;
    Ok(isi)
}

fn main() {
    println!("=== 1. Unrecoverable Error (panic!) ===");
    println!("(Baris panic! dikomentari agar demo lain tetap berjalan)");
    // panic!("Aplikasi mengalami kesalahan fatal!");

    println!("\n=== 2. Recoverable Error dengan Result & match ===");
    match File::open("tidak_ada.txt") {
        Ok(_file) => println!("File berhasil dibuka"),
        Err(error) => println!("Gagal membuka file: {}", error),
    }

    println!("\n=== 3. Menggunakan unwrap() dan expect() ===");
    let hasil_ok: Result<i32, &str> = Ok(42);
    println!("Nilai unwrap(): {}", hasil_ok.unwrap());
    println!("Nilai expect(): {}", hasil_ok.expect("Gagal mengambil nilai"));

    println!("\n=== 4. Menggunakan Operator ? ===");
    match baca_file("tidak_ada.txt") {
        Ok(teks) => println!("Isi file:\n{}", teks),
        Err(error) => println!("Gagal membaca file: {}", error),
    }
}
