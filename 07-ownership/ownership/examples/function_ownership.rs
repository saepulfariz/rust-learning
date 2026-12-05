fn main() {
    let s = String::from("rust");
    ambil_ownership(s);
    // println!("{}", s); // Error: ownership s sudah pindah ke fungsi

    let angka = 5;
    cetak(angka);
    println!("Angka masih bisa digunakan: {}", angka);
}

fn ambil_ownership(teks: String) {
    println!("String: {}", teks);
}

fn cetak(nilai: i32) {
    println!("Nilai: {}", nilai);
}
