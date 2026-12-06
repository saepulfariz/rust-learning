fn main() {
    let angka = [10, 20, 30, 40, 50];

    let bagian = &angka[1..4];

    for nilai in bagian {
        println!("{}", nilai);
    }
}
