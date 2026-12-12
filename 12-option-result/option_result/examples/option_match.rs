fn main() {
    let angka: Option<i32> = Some(10);
    let kosong: Option<i32> = None;

    match angka {
        Some(n) => println!("Angka: {}", n),
        None => println!("Tidak ada angka"),
    }

    match kosong {
        Some(n) => println!("Angka: {}", n),
        None => println!("Nilai kosong"),
    }
}
