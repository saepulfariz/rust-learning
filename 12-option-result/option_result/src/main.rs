fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Tidak bisa membagi dengan nol"))
    } else {
        Ok(a / b)
    }
}

fn hitung() -> Result<(), String> {
    let n1 = bagi(10, 2)?;
    let n2 = bagi(20, 0)?;

    println!("Hasil total: {}", n1 + n2);

    Ok(())
}

fn main() {
    println!("=== 1. Option dengan match ===");
    let angka: Option<i32> = Some(10);
    let kosong: Option<i32> = None;

    match angka {
        Some(n) => println!("Angka: {}", n),
        None => println!("Tidak ada angka"),
    }

    match kosong {
        Some(n) => println!("Angka: {}", n),
        None => println!("Nilai kosong"),
    }

    println!("\n=== 2. Option dengan if let ===");
    let nama: Option<&str> = Some("Rustacean");
    if let Some(n) = nama {
        println!("Halo, {}", n);
    }

    println!("\n=== 3. Result dengan match ===");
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

    println!("\n=== 4. Operator ? ===");
    let res = hitung();
    println!("{:?}", res);
}
