mod math {
    pub fn tambah(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn kali(a: i32, b: i32) -> i32 {
        a * b
    }
}

fn main() {
    let hasil_tambah = math::tambah(3, 4);
    let hasil_kali = math::kali(5, 6);

    println!("Hasil tambah: {}", hasil_tambah);
    println!("Hasil kali: {}", hasil_kali);
}
