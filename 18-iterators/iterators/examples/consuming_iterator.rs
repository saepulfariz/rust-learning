fn main() {
    let angka = vec![1, 2, 3, 4, 5];

    // Menghitung jumlah seluruh angka
    let total: i32 = angka.iter().sum();
    println!("Total: {}", total);

    // Mengalikan setiap angka dengan 2
    let hasil: Vec<i32> = angka.iter().map(|x| x * 2).collect();
    println!("Hasil map: {:?}", hasil);

    // Mengambil angka genap
    let genap: Vec<i32> = angka.iter().filter(|&&x| x % 2 == 0).copied().collect();
    println!("Angka genap: {:?}", genap);
}
