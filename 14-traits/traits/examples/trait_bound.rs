use std::fmt::Display;

fn cetak<T: Display>(x: T) {
    println!("Isi: {}", x);
}

fn main() {
    cetak(42);
    cetak("Rustacean");
}
