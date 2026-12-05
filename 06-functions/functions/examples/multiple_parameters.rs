fn main() {
    let luas = hitung_luas(5, 10);

    println!("Luas persegi panjang: {}", luas);
}

fn hitung_luas(panjang: i32, lebar: i32) -> i32 {
    panjang * lebar
}
