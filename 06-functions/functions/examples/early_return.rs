fn main() {
    let hasil = bagi(10, 0);

    println!("Hasil: {}", hasil);
}

fn bagi(a: i32, b: i32) -> i32 {
    if b == 0 {
        return 0;
    }

    a / b
}
