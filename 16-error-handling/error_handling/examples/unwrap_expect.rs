use std::fs::File;

fn main() {
    // Menggunakan unwrap()
    let file1 = File::open("data.txt").unwrap();
    println!("File berhasil dibuka (unwrap): {:?}", file1);

    // Menggunakan expect()
    let file2 = File::open("data.txt")
        .expect("Tidak dapat membuka file data.txt");
    println!("File berhasil dibuka (expect): {:?}", file2);
}
