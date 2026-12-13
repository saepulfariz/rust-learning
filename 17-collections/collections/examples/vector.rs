fn main() {
    // Membuat Vector dengan Vec::new()
    let mut angka: Vec<i32> = Vec::new();
    angka.push(10);
    angka.push(20);
    angka.push(30);
    println!("Data angka: {:?}", angka);

    // Membuat Vector dengan macro vec!
    let daftar = vec![1, 2, 3, 4, 5];
    println!("Daftar: {:?}", daftar);
    println!("Elemen pertama: {}", daftar[0]);

    // Mengakses elemen secara aman dengan get()
    match angka.get(5) {
        Some(nilai) => println!("Nilai: {}", nilai),
        None => println!("Indeks tidak ditemukan"),
    }

    // Iterasi Vector
    for nilai in &angka {
        println!("Nilai: {}", nilai);
    }
}
