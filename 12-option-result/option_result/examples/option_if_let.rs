fn main() {
    let nama: Option<&str> = Some("Rustacean");

    if let Some(n) = nama {
        println!("Halo, {}", n);
    }
}
