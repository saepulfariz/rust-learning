fn main() {
    let mut angka = vec![1, 2, 3];

    for n in angka.iter_mut() {
        *n *= 2;
    }

    println!("{:?}", angka);
}
