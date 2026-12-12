fn main() {
    let status = Some(5);

    if let Some(number) = status {
        println!("Angka: {}", number);
    } else {
        println!("Bukan angka");
    }
}
