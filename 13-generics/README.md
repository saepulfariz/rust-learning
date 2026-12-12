# Belajar Rust: Generics

**Generics** merupakan salah satu fitur penting dalam bahasa pemrograman Rust. Fitur ini memungkinkan kita membuat fungsi, `struct`, dan `enum` yang dapat digunakan dengan berbagai tipe data tanpa harus menulis implementasi yang berulang.

Dengan menggunakan generics, kode menjadi lebih fleksibel, *reusable*, dan tetap memiliki keamanan tipe data (*type safety*).

Pada pembahasan ini, kita akan mempelajari penggunaan generics mulai dari fungsi hingga penerapan *trait bound*.

## Daftar Materi

- [1. Fungsi dengan Generics](#1-fungsi-dengan-generics)
- [2. Struct dengan Generics](#2-struct-dengan-generics)
- [3. Enum dengan Generics](#3-enum-dengan-generics)
- [4. Multiple Generics](#4-multiple-generics)
- [5. Batasan Generics (Trait Bound)](#5-batasan-generics-trait-bound)
- [6. Kesimpulan](#6-kesimpulan)

## 1. Fungsi dengan Generics

Tanpa generics, kita perlu membuat fungsi berbeda untuk menangani tipe data yang berbeda.

Contohnya:

```rust
fn cetak_integer(nilai: i32) {
    println!("Integer: {}", nilai);
}

fn cetak_desimal(nilai: f64) {
    println!("Desimal: {}", nilai);
}
```

Kedua fungsi tersebut memiliki tujuan yang sama, tetapi menerima tipe data berbeda.

Kita bisa menyederhanakannya menggunakan generics:

```rust
fn cetak<T>(nilai: T) {
    println!("Data berhasil diterima");
}

fn main() {
    cetak(10);
    cetak(3.14);
    cetak("Belajar Rust");
}
```

Pada contoh tersebut, `T` merupakan parameter tipe generik.

Rust akan menentukan tipe konkret berdasarkan argumen yang diberikan ketika fungsi dipanggil.

> **Catatan:** Contoh tersebut tidak mencetak `nilai` secara langsung karena tipe `T` belum memiliki batasan trait yang diperlukan untuk melakukan formatting.

## 2. Struct dengan Generics

Generics juga dapat diterapkan pada `struct`. Dengan begitu, sebuah `struct` dapat menyimpan berbagai jenis tipe data.

Contohnya:

```rust
struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let titik1 = Point {
        x: 10,
        y: 20,
    };

    let titik2 = Point {
        x: 1.5,
        y: 2.5,
    };

    println!("Titik 1: ({}, {})", titik1.x, titik1.y);
    println!("Titik 2: ({}, {})", titik2.x, titik2.y);
}
```

Pada implementasi tersebut:

- `Point<T>` merupakan `struct` dengan parameter generik.
- `titik1` menggunakan tipe `i32`.
- `titik2` menggunakan tipe `f64`.

Kedua variabel menggunakan `struct` yang sama, tetapi dengan tipe data berbeda.

Karena kedua field menggunakan `T`, nilai `x` dan `y` harus memiliki tipe yang sama.

## 3. Enum dengan Generics

`enum` juga mendukung penggunaan generics.

Bahkan, Rust menyediakan enum bawaan seperti `Option<T>` dan `Result<T, E>` yang menggunakan konsep ini.

Kita dapat membuat enum generik sendiri:

```rust
enum MyOption<T> {
    Some(T),
    None,
}

fn main() {
    let angka = MyOption::Some(100);

    let kosong: MyOption<i32> = MyOption::None;

    match angka {
        MyOption::Some(nilai) => {
            println!("Nilai: {}", nilai);
        }
        MyOption::None => {
            println!("Tidak ada data");
        }
    }

    match kosong {
        MyOption::Some(nilai) => {
            println!("Nilai: {}", nilai);
        }
        MyOption::None => {
            println!("Data kosong");
        }
    }
}
```

Pada contoh tersebut, `MyOption<T>` mempunyai dua kemungkinan kondisi:

- `Some(T)`: menyimpan sebuah nilai.
- `None`: menunjukkan bahwa tidak ada nilai.

Tipe data yang disimpan dalam `Some` ditentukan melalui parameter generik `T`.

## 4. Multiple Generics

Satu fungsi atau `struct` juga dapat menggunakan lebih dari satu parameter generik.

Contohnya:

```rust
struct Pair<T, U> {
    first: T,
    second: U,
}

fn main() {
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
}
```

Pada contoh tersebut, `Pair<T, U>` mempunyai dua parameter generik:

- `T` digunakan untuk field `first`.
- `U` digunakan untuk field `second`.

Dengan demikian, setiap field dapat menggunakan tipe data yang berbeda.

## 5. Batasan Generics (Trait Bound)

Generics secara default dapat menerima berbagai tipe data. Namun, terkadang kita membutuhkan kemampuan tertentu dari tipe yang digunakan.

Untuk mengatur persyaratan tersebut, Rust menyediakan fitur bernama **Trait Bound**.

Contohnya:

```rust
fn cetak<T: std::fmt::Display>(nilai: T) {
    println!("Nilai: {}", nilai);
}

fn main() {
    cetak(42);
    cetak("Halo Rust");

    // Baris berikut tidak dapat dikompilasi:
    // cetak(vec![1, 2, 3]);
}
```

Pada fungsi tersebut terdapat deklarasi:

```rust
T: std::fmt::Display
```

Artinya, tipe data yang digunakan sebagai `T` harus mengimplementasikan trait `Display`.

Trait `Display` memungkinkan suatu tipe data ditampilkan menggunakan format `{}`.

Karena `Vec<i32>` tidak mengimplementasikan `Display`, tipe tersebut tidak dapat digunakan pada fungsi di atas.

Trait bound membantu memastikan bahwa tipe generik memiliki kemampuan yang dibutuhkan oleh suatu fungsi atau `struct`.

## 6. Kesimpulan

Generics merupakan fitur Rust yang membantu kita membuat kode lebih fleksibel dan dapat digunakan kembali.

Beberapa hal yang telah dipelajari:

- **Function Generics**: Membuat fungsi yang dapat menerima berbagai tipe data.
- **Struct Generics**: Membuat struktur data yang mendukung tipe data berbeda.
- **Enum Generics**: Membuat enum dengan varian yang dapat menyimpan tipe generik.
- **Multiple Generics**: Menggunakan beberapa parameter tipe dalam satu deklarasi.
- **Trait Bound**: Membatasi tipe generik berdasarkan trait yang harus dimilikinya.

Dengan memahami generics, kita dapat menulis program Rust yang lebih modular, efisien, dan tetap aman dari kesalahan tipe data.

Materi selanjutnya adalah **Trait** di Rust, yaitu fitur untuk mendefinisikan perilaku yang dapat diimplementasikan oleh berbagai tipe data.

Selamat belajar dan terus berlatih menggunakan Rust!
