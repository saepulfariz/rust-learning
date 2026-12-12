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
    let res = hitung();

    println!("{:?}", res);
}
