fn main() {
    println!("=== 1. Membuat Iterator (iter) ===");
    let angka = vec![10, 20, 30];
    for n in angka.iter() {
        println!("Angka: {}", n);
    }

    println!("\n=== 2. Iterator Mutable (iter_mut) ===");
    let mut mut_angka = vec![1, 2, 3];
    for n in mut_angka.iter_mut() {
        *n *= 2;
    }
    println!("{:?}", mut_angka);

    println!("\n=== 3. Mengonsumsi Iterator (sum, map, filter, collect) ===");
    let daftar = vec![1, 2, 3, 4, 5];
    let total: i32 = daftar.iter().sum();
    println!("Total: {}", total);

    let dikali_dua: Vec<i32> = daftar.iter().map(|x| x * 2).collect();
    println!("Hasil map: {:?}", dikali_dua);

    let genap: Vec<i32> = daftar.iter().filter(|&&x| x % 2 == 0).copied().collect();
    println!("Angka genap: {:?}", genap);

    println!("\n=== 4. Iterator dengan next() ===");
    let nilai = vec![100, 200, 300];
    let mut iter_manual = nilai.iter();
    println!("{:?}", iter_manual.next());
    println!("{:?}", iter_manual.next());
    println!("{:?}", iter_manual.next());
    println!("{:?}", iter_manual.next());

    println!("\n=== 5. Lazy Evaluation ===");
    let sumber = vec![1, 2, 3];
    let iter_lazy = sumber.iter().map(|x| {
        println!("Memproses angka: {}", x);
        x * 2
    });
    let hasil_lazy: Vec<i32> = iter_lazy.collect();
    println!("Hasil: {:?}", hasil_lazy);
}
