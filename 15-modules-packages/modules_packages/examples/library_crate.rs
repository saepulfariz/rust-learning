use modules_packages::math;
use modules_packages::utils::string_utils;

fn main() {
    let hasil_tambah = math::tambah(10, 5);
    let hasil_kali = math::kali(5, 6);

    println!("Hasil tambah (dari library crate): {}", hasil_tambah);
    println!("Hasil kali (dari library crate): {}", hasil_kali);

    string_utils::cetak("Halo Rust dari sub-module library crate!");
}
