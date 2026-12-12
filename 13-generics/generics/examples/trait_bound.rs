fn cetak<T: std::fmt::Display>(nilai: T) {
    println!("Nilai: {}", nilai);
}

fn main() {
    cetak(42);
    cetak("Halo Rust");

    // Baris berikut tidak dapat dikompilasi karena Vec<i32> tidak mengimplementasikan Display:
    // cetak(vec![1, 2, 3]);
}
