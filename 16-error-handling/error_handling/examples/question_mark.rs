use std::fs::File;
use std::io::{self, Read};

fn baca_file() -> Result<String, io::Error> {
    let mut file = File::open("data.txt")?;

    let mut isi = String::new();

    file.read_to_string(&mut isi)?;

    Ok(isi)
}

fn main() {
    match baca_file() {
        Ok(teks) => {
            println!("Isi file:\n{}", teks);
        }
        Err(error) => {
            println!("Gagal membaca file: {}", error);
        }
    }
}
