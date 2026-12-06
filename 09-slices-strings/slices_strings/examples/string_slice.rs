fn main() {
    let teks: &str = "Belajar Rust";
    println!("{}", teks);

    let kata = String::from("Programming");
    let bagian = &kata[0..7];
    println!("Hasil slice: {}", bagian);
}
