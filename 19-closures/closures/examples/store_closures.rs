fn main() {
    let tambah_satu = |x: i32| x + 1;
    let kali_dua = |x: i32| x * 2;

    println!("5 + 1 = {}", tambah_satu(5));
    println!("5 * 2 = {}", kali_dua(5));

    // Menyimpan beberapa closure dalam satu Vec menggunakan trait object
    let operasi: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|x| x + 1),
        Box::new(|x| x * 2),
    ];

    for fungsi in operasi {
        println!("{}", fungsi(5));
    }
}
