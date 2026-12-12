use rand::Rng;

fn main() {
    let mut rng = rand::thread_rng();

    let angka: i32 = rng.gen_range(1..=10);

    println!("Angka acak: {}", angka);
}
