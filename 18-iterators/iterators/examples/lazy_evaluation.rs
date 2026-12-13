fn main() {
    let angka = vec![1, 2, 3];

    let iter = angka.iter().map(|x| {
        println!("Memproses angka: {}", x);
        x * 2
    });

    // Proses map belum dijalankan.
    // Iterator baru dikonsumsi pada collect().
    let hasil: Vec<i32> = iter.collect();

    println!("Hasil: {:?}", hasil);
}
