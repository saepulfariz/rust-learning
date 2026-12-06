fn main() {
    let mut teks = String::from("Halo");

    teks.push_str(", Rust");
    teks.push('!');

    println!("{}", teks);
    println!("Panjang (byte): {}", teks.len());
    println!("Apakah kosong? {}", teks.is_empty());

    teks.clear();
    println!("Setelah clear, apakah kosong? {}", teks.is_empty());
}
