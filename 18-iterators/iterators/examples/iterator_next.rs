fn main() {
    let angka = vec![100, 200, 300];
    let mut iter = angka.iter();

    println!("{:?}", iter.next());
    println!("{:?}", iter.next());
    println!("{:?}", iter.next());
    println!("{:?}", iter.next());
}
