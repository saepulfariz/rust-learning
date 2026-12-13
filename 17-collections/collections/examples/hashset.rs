use std::collections::HashSet;

fn main() {
    let mut buah = HashSet::new();

    buah.insert("Apel");
    buah.insert("Jeruk");
    buah.insert("Mangga");
    buah.insert("Apel"); // Duplikat tidak akan ditambahkan

    println!("Jumlah data: {}", buah.len());
    println!("Isi HashSet: {:?}", buah);

    if buah.contains("Jeruk") {
        println!("Jeruk tersedia");
    } else {
        println!("Jeruk tidak tersedia");
    }

    buah.remove("Jeruk");
    println!("Setelah remove Jeruk: {:?}", buah);
}
