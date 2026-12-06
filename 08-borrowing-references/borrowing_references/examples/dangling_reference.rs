// Contoh kode yang tidak valid (akan error saat kompilasi):
// fn buat_ref() -> &String {
//     let s = String::from("halo");
//     &s
// }

fn buat_string() -> String {
    let s = String::from("halo");

    s
}

fn main() {
    let hasil = buat_string();

    println!("{}", hasil);
}
