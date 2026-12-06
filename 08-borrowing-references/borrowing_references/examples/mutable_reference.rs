fn main() {
    let mut s = String::from("hello");

    ubah(&mut s);

    println!("Setelah diubah: {}", s);
}

fn ubah(teks: &mut String) {
    teks.push_str(" world");
}
