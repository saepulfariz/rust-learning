use std::fmt::{Debug, Display};

fn cetak_info<T: Display + Debug>(x: T) {
    println!("Display: {}", x);
    println!("Debug: {:?}", x);
}

fn main() {
    let angka = 100;

    cetak_info(angka);
}
