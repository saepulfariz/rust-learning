# Belajar Rust Dasar #11: Enum & Pattern Matching

## Daftar Isi

- [1. Mengenal Enum](#1-mengenal-enum)
- [2. Membuat Enum](#2-membuat-enum)
- [3. Enum dengan Data](#3-enum-dengan-data)
- [4. Enum dengan Struct](#4-enum-dengan-struct)
- [5. Pattern Matching dengan `match`](#5-pattern-matching-dengan-match)
- [6. Pattern Matching dengan `if let`](#6-pattern-matching-dengan-if-let)
- [7. Kesimpulan](#7-kesimpulan)

## 1. Mengenal Enum

Dalam Rust, kita dapat menggunakan `struct` untuk mengelompokkan beberapa data menjadi satu kesatuan.

Namun, ada situasi ketika kita membutuhkan sebuah tipe data yang memiliki beberapa pilihan nilai tertentu.

Sebagai contoh, sebuah sistem pemesanan memiliki beberapa status:

- `Pending`: Pesanan menunggu.
- `Processing`: Pesanan sedang diproses.
- `Completed`: Pesanan selesai.

Untuk kebutuhan seperti ini, Rust menyediakan fitur bernama **Enum** (*Enumeration*).

Enum merupakan tipe data yang memungkinkan kita mendefinisikan sekumpulan varian dalam satu tipe.

Selain itu, Rust memiliki fitur **Pattern Matching** yang digunakan untuk memeriksa dan mencocokkan nilai berdasarkan pola tertentu.

## 2. Membuat Enum

Untuk membuat enum, kita menggunakan keyword `enum`.

Contoh:

```rust
enum OrderStatus {
    Pending,
    Processing,
    Completed,
}

fn main() {
    let status = OrderStatus::Processing;

    match status {
        OrderStatus::Pending => {
            println!("Pesanan sedang menunggu");
        }
        OrderStatus::Processing => {
            println!("Pesanan sedang diproses");
        }
        OrderStatus::Completed => {
            println!("Pesanan selesai");
        }
    }
}
```

Pada contoh tersebut, kita membuat enum bernama `OrderStatus` dengan tiga varian:

- `Pending`
- `Processing`
- `Completed`

Untuk mengakses varian enum, kita menggunakan operator `::`.

Contohnya:

```rust
OrderStatus::Processing
```

Rust juga memiliki fitur pemeriksaan kelengkapan pola pada `match`.

Artinya, setiap varian enum harus ditangani. Jika terdapat varian yang belum ditangani, compiler akan memberikan error.

## 3. Enum dengan Data

Enum di Rust tidak hanya berisi nama varian, tetapi juga dapat menyimpan data.

Setiap varian bahkan dapat memiliki tipe data dan jumlah nilai yang berbeda.

Contoh:

```rust
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
}

fn main() {
    let circle = Shape::Circle(10.0);
    let rectangle = Shape::Rectangle(5.0, 8.0);

    match circle {
        Shape::Circle(radius) => {
            println!("Lingkaran dengan jari-jari {}", radius);
        }
        Shape::Rectangle(_, _) => {
            println!("Bukan lingkaran");
        }
    }

    match rectangle {
        Shape::Circle(_) => {
            println!("Bukan persegi panjang");
        }
        Shape::Rectangle(length, width) => {
            println!("Persegi panjang {} x {}", length, width);
        }
    }
}
```

Pada contoh di atas:

- `Circle` menyimpan satu nilai bertipe `f64`.
- `Rectangle` menyimpan dua nilai bertipe `f64`.

Ketika menggunakan `match`, kita dapat mengambil nilai yang tersimpan di dalam varian enum.

Simbol `_` digunakan untuk mengabaikan nilai yang tidak diperlukan.

## 4. Enum dengan Struct

Enum juga dapat menyimpan data yang berasal dari tipe `struct`.

Cara ini berguna ketika kita ingin merepresentasikan beberapa jenis pesan atau kondisi dengan struktur data yang berbeda.

Contoh:

```rust
struct Point {
    x: i32,
    y: i32,
}

enum Message {
    Quit,
    Move(Point),
    Write(String),
}

fn main() {
    let message1 = Message::Quit;

    let message2 = Message::Move(Point {
        x: 10,
        y: 20,
    });

    let message3 = Message::Write(
        String::from("Halo Rust")
    );

    match message2 {
        Message::Quit => {
            println!("Keluar");
        }
        Message::Move(point) => {
            println!("Pindah ke {}, {}", point.x, point.y);
        }
        Message::Write(text) => {
            println!("Pesan: {}", text);
        }
    }
}
```

Pada contoh tersebut, enum `Message` mempunyai tiga varian:

- `Quit`: Tidak menyimpan data tambahan.
- `Move`: Menyimpan data bertipe `Point`.
- `Write`: Menyimpan data berupa `String`.

Dengan demikian, enum dapat digunakan untuk merepresentasikan berbagai bentuk data dalam satu tipe.

## 5. Pattern Matching dengan `match`

Keyword `match` digunakan untuk memeriksa suatu nilai dan menjalankan kode berdasarkan pola yang sesuai.

Contoh:

```rust
fn main() {
    let number = 3;

    match number {
        1 => println!("Satu"),
        2 | 3 => println!("Dua atau Tiga"),
        4..=10 => println!("Antara 4 sampai 10"),
        _ => println!("Selain itu"),
    }
}
```

Beberapa pola yang digunakan pada contoh tersebut:

1. **Pola nilai tunggal**

```rust
1 => println!("Satu"),
```

Digunakan untuk mencocokkan nilai tertentu.

2. **Menggabungkan beberapa pola**

```rust
2 | 3 => println!("Dua atau Tiga"),
```

Operator `|` memungkinkan kita mencocokkan beberapa nilai dalam satu kondisi.

3. **Menggunakan range**

```rust
4..=10 => println!("Antara 4 sampai 10"),
```

Digunakan untuk mencocokkan nilai dari `4` hingga `10`, termasuk kedua batasnya.

4. **Menggunakan wildcard**

```rust
_ => println!("Selain itu"),
```

Simbol `_` berfungsi sebagai pola umum untuk menangani nilai yang belum dicocokkan oleh pola sebelumnya.

## 6. Pattern Matching dengan `if let`

Selain `match`, Rust juga menyediakan `if let`.

Fitur ini berguna ketika kita hanya ingin memeriksa satu pola tertentu tanpa harus menuliskan seluruh kemungkinan kondisi.

Contoh:

```rust
fn main() {
    let status = Some(5);

    if let Some(number) = status {
        println!("Angka: {}", number);
    } else {
        println!("Bukan angka");
    }
}
```

Pada contoh tersebut, kita menggunakan `Some(5)` yang merupakan salah satu varian dari enum bawaan `Option`.

Jika nilai `status` cocok dengan pola `Some(number)`, maka nilai di dalamnya akan disimpan ke variabel `number`.

Sebaliknya, jika nilainya tidak cocok, blok `else` akan dijalankan.

Perbedaan penggunaannya:

- `match`: Cocok untuk menangani berbagai kemungkinan pola.
- `if let`: Cocok ketika hanya ada satu pola yang ingin diperiksa.

## 7. Kesimpulan

Pada pembelajaran ini, kita telah mengenal dua fitur penting dalam bahasa pemrograman Rust, yaitu **Enum** dan **Pattern Matching**.

Hal-hal yang telah dipelajari:

- Enum digunakan untuk mendefinisikan tipe data dengan beberapa varian.
- Enum dapat menyimpan data pada setiap variannya.
- Enum dapat menggunakan tipe data kompleks seperti `struct`.
- `match` digunakan untuk mencocokkan berbagai kemungkinan pola.
- `if let` digunakan untuk memeriksa pola tertentu dengan sintaks yang lebih ringkas.

Enum dan Pattern Matching merupakan fitur penting dalam Rust karena membantu kita membuat program yang lebih terstruktur, ekspresif, dan aman.

Pada materi berikutnya, kita dapat mempelajari **Option dan Result**, dua enum bawaan Rust yang digunakan untuk menangani nilai yang mungkin tidak tersedia serta operasi yang berpotensi menghasilkan error.

Selamat belajar Rust!
