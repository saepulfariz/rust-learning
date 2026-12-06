fn main() {
    let mut s = String::from("data");

    let r1 = &s;
    let r2 = &s;

    // Tidak diperbolehkan ketika r1 dan r2 masih digunakan.
    // let r3 = &mut s;

    println!("{}, {}", r1, r2);

    // Setelah r1 dan r2 tidak lagi digunakan, mutable reference diperbolehkan:
    let r3 = &mut s;
    r3.push_str(" baru");
    println!("Setelah diubah melalui r3: {}", r3);
}
