fn main() {
    let s1 = String::from("hello");

    cetak(&s1);

    println!("Masih bisa menggunakan s1: {}", s1);
}

fn cetak(s: &String) {
    println!("Isi: {}", s);
}
