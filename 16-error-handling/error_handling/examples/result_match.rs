use std::fs::File;

fn main() {
    let file = File::open("data.txt");

    match file {
        Ok(_file) => {
            println!("File berhasil dibuka");
        }
        Err(error) => {
            println!("Gagal membuka file: {}", error);
        }
    }
}
