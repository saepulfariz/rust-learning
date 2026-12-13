use std::collections::HashMap;

fn main() {
    let mut nilai = HashMap::new();

    nilai.insert(String::from("Andi"), 80);
    nilai.insert(String::from("Budi"), 85);
    nilai.insert(String::from("Citra"), 95);

    // Mengubah value pada key yang sudah ada
    nilai.insert(String::from("Andi"), 90);

    if let Some(skor) = nilai.get("Andi") {
        println!("Nilai Andi: {}", skor);
    }

    for (nama, skor) in &nilai {
        println!("{} memperoleh nilai {}", nama, skor);
    }
}
