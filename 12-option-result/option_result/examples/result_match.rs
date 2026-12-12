fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Tidak bisa membagi dengan nol"))
    } else {
        Ok(a / b)
    }
}

fn main() {
    let hasil = bagi(10, 2);
    let gagal = bagi(10, 0);

    match hasil {
        Ok(n) => println!("Hasil: {}", n),
        Err(e) => println!("Error: {}", e),
    }

    match gagal {
        Ok(n) => println!("Hasil: {}", n),
        Err(e) => println!("Error: {}", e),
    }
}
