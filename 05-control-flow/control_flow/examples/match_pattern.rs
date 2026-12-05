fn main() {
    let number = 2;

    match number {
        1 => println!("Satu"),
        2 | 3 => println!("Dua atau Tiga"),
        4..=10 => println!("Antara 4 sampai 10"),
        _ => println!("Selain itu"),
    }
}
