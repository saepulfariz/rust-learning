fn main() {
    let angka = vec![1, 2, 3, 4, 5];

    let hasil: Vec<i32> = angka
        .iter()
        .map(|x| x * 2)
        .filter(|x| *x > 5)
        .collect();

    println!("Hasil: {:?}", hasil);
}
