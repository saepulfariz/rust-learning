fn main() {
    println!("=== 1. String Slice (&str) ===");
    let literal: &str = "Belajar Rust";
    println!("{}", literal);

    let kata = String::from("Programming");
    let bagian_kata = &kata[0..7];
    println!("Hasil slice: {}", bagian_kata);

    println!("\n=== 2. Owned String (String) ===");
    let mut teks = String::from("Halo");
    teks.push_str(", Rust");
    teks.push('!');
    println!("{} (panjang: {} byte)", teks, teks.len());

    println!("\n=== 3. Perbedaan String dan &str di Fungsi ===");
    let nama = String::from("Andi");
    sapa(&nama);
    sapa("Budi");

    println!("\n=== 4. Slice pada Array ===");
    let angka = [10, 20, 30, 40, 50];
    let bagian_angka = &angka[1..4];
    for nilai in bagian_angka {
        println!("{}", nilai);
    }
}

fn sapa(nama: &str) {
    println!("Halo, {}!", nama);
}
