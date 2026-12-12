struct Point<T> {
    x: T,
    y: T,
}

enum MyOption<T> {
    Some(T),
    None,
}

struct Pair<T, U> {
    first: T,
    second: U,
}

fn terima<T>(_nilai: T) {
    println!("Data berhasil diterima");
}

fn cetak<T: std::fmt::Display>(nilai: T) {
    println!("Nilai: {}", nilai);
}

fn main() {
    println!("=== 1. Fungsi dengan Generics ===");
    terima(10);
    terima(3.14);
    terima("Belajar Rust");

    println!("\n=== 2. Struct dengan Generics ===");
    let titik1 = Point { x: 10, y: 20 };
    let titik2 = Point { x: 1.5, y: 2.5 };
    println!("Titik 1: ({}, {})", titik1.x, titik1.y);
    println!("Titik 2: ({}, {})", titik2.x, titik2.y);

    println!("\n=== 3. Enum dengan Generics ===");
    let angka = MyOption::Some(100);
    let kosong: MyOption<i32> = MyOption::None;

    match angka {
        MyOption::Some(nilai) => println!("Nilai: {}", nilai),
        MyOption::None => println!("Tidak ada data"),
    }
    match kosong {
        MyOption::Some(nilai) => println!("Nilai: {}", nilai),
        MyOption::None => println!("Data kosong"),
    }

    println!("\n=== 4. Multiple Generics ===");
    let data1 = Pair {
        first: 10,
        second: "Rust",
    };
    let data2 = Pair {
        first: 3.14,
        second: true,
    };
    println!("Data 1: {}, {}", data1.first, data1.second);
    println!("Data 2: {}, {}", data2.first, data2.second);

    println!("\n=== 5. Trait Bound ===");
    cetak(42);
    cetak("Halo Rust");
}
