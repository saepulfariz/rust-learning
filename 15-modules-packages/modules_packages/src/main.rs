mod math;
mod utils;

use rand::Rng;

mod inline_math {
    pub fn tambah(a: i32, b: i32) -> i32 {
        a + b
    }
}

fn main() {
    println!("=== 1. Module Inline ===");
    println!("Hasil tambah: {}", inline_math::tambah(3, 4));

    println!("\n=== 2. Module di File Terpisah (src/math.rs) ===");
    println!("Hasil tambah: {}", math::tambah(3, 4));
    println!("Hasil kali: {}", math::kali(5, 6));

    println!("\n=== 3. Sub-Module (src/utils/string_utils.rs) ===");
    utils::string_utils::cetak("Halo Rust!");

    println!("\n=== 4. Crate Eksternal (rand) ===");
    let mut rng = rand::thread_rng();
    let angka: i32 = rng.gen_range(1..=10);
    println!("Angka acak (1..=10): {}", angka);
}
