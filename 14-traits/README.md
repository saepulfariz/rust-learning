# Belajar Rust Dasar #14: Trait

## Daftar Isi

- [Mengenal Trait](#mengenal-trait)
- [Membuat Trait](#membuat-trait)
- [Mengimplementasikan Trait](#mengimplementasikan-trait)
- [Default Implementation](#default-implementation)
- [Trait Bound pada Generics](#trait-bound-pada-generics)
- [Multiple Trait Bound](#multiple-trait-bound)
- [Operator Overloading dengan Trait](#operator-overloading-dengan-trait)
- [Kesimpulan](#kesimpulan)

## Mengenal Trait

Pada pembahasan sebelumnya, kita telah mempelajari **Generics** di Rust. Generics memungkinkan kita membuat fungsi, `struct`, maupun `enum` yang dapat bekerja dengan berbagai tipe data.

Selanjutnya, kita akan mempelajari salah satu konsep penting dalam Rust, yaitu **Trait**.

Trait merupakan mekanisme untuk mendefinisikan sekumpulan perilaku (*behavior*) yang dapat dimiliki oleh berbagai tipe data. Konsep ini memiliki kemiripan dengan *interface* pada bahasa pemrograman seperti Java dan Go.

Melalui trait, kita dapat menentukan method yang harus disediakan oleh suatu tipe. Selain itu, trait juga menjadi dasar untuk beberapa fitur Rust, seperti:

- Polymorphism.
- Generic constraints atau trait bounds.
- Default method implementation.
- Operator overloading.

Mari kita pelajari penerapannya melalui beberapa contoh.

## Membuat Trait

Untuk mendefinisikan trait, Rust menyediakan keyword `trait`. Di dalamnya kita dapat mendeklarasikan method yang nantinya perlu diimplementasikan oleh tipe yang menggunakan trait tersebut.

Contoh:

```rust
trait Deskripsi {
    fn deskripsi(&self) -> String;
}
```

Pada contoh tersebut, kita membuat trait bernama `Deskripsi` yang memiliki satu method, yaitu `deskripsi()`.

Method tersebut menerima referensi terhadap instance melalui `&self` dan menghasilkan nilai bertipe `String`.

Perlu diperhatikan bahwa pada tahap deklarasi ini, kita baru menentukan kontrak perilakunya. Implementasi method akan diberikan oleh tipe yang menggunakan trait tersebut.

## Mengimplementasikan Trait

Trait dapat diterapkan pada sebuah `struct` menggunakan keyword `impl`.

Berikut contohnya:

```rust
struct Person {
    name: String,
    age: u32,
}

trait Deskripsi {
    fn deskripsi(&self) -> String;
}

impl Deskripsi for Person {
    fn deskripsi(&self) -> String {
        format!("{} berusia {}", self.name, self.age)
    }
}

fn main() {
    let user = Person {
        name: String::from("Andi"),
        age: 25,
    };

    println!("{}", user.deskripsi());
}
```

Pada kode tersebut, struct `Person` mengimplementasikan trait `Deskripsi`.

Artinya, `Person` harus menyediakan implementasi method `deskripsi()` sesuai dengan deklarasi yang terdapat pada trait.

Setelah implementasi tersedia, method tersebut dapat dipanggil melalui instance struct:

```rust
user.deskripsi();
```

Dengan pendekatan ini, beberapa tipe berbeda dapat memiliki perilaku yang sama melalui trait, meskipun masing-masing memiliki implementasi yang berbeda.

## Default Implementation

Rust juga memungkinkan kita menyediakan implementasi bawaan (*default implementation*) pada method sebuah trait.

Dengan begitu, tipe yang mengimplementasikan trait tidak harus menulis ulang method tersebut apabila implementasi bawaan sudah sesuai kebutuhan.

Contoh:

```rust
trait Greet {
    fn say_hello(&self) {
        println!("Hello dari trait!");
    }
}

struct Robot;

impl Greet for Robot {}

fn main() {
    let robot = Robot;

    robot.say_hello();
}
```

Pada contoh tersebut, trait `Greet` menyediakan implementasi default untuk method `say_hello()`.

Struct `Robot` cukup mengimplementasikan trait tanpa perlu mendefinisikan ulang method tersebut.

Jika ingin memberikan perilaku yang berbeda, implementasi default tetap bisa ditimpa dengan implementasi milik tipe yang bersangkutan.

## Trait Bound pada Generics

Trait juga dapat digunakan untuk menentukan kemampuan yang wajib dimiliki oleh sebuah tipe generik.

Mekanisme ini dikenal sebagai **Trait Bound**.

Contohnya:

```rust
use std::fmt::Display;

fn cetak<T: Display>(x: T) {
    println!("Isi: {}", x);
}

fn main() {
    cetak(42);
    cetak("Rustacean");
}
```

Pada fungsi `cetak()`, tipe generik `T` memiliki batasan berupa trait `Display`.

Artinya, fungsi tersebut hanya dapat menerima tipe yang menyediakan implementasi `Display`.

Trait bound sangat berguna ketika sebuah fungsi membutuhkan perilaku tertentu dari tipe data yang diterimanya.

## Multiple Trait Bound

Satu tipe generik juga dapat diwajibkan mengimplementasikan lebih dari satu trait.

Caranya adalah dengan menggabungkan beberapa trait menggunakan operator `+`.

Contoh:

```rust
use std::fmt::{Debug, Display};

fn cetak_info<T: Display + Debug>(x: T) {
    println!("Display: {}", x);
    println!("Debug: {:?}", x);
}

fn main() {
    let angka = 100;

    cetak_info(angka);
}
```

Pada contoh tersebut, tipe `T` harus mengimplementasikan dua trait sekaligus:

- `Display`, untuk menghasilkan representasi data yang ditujukan bagi pengguna.
- `Debug`, untuk menghasilkan representasi data yang membantu proses debugging.

Jika suatu tipe tidak mengimplementasikan salah satu trait tersebut, tipe itu tidak dapat digunakan sebagai argumen fungsi `cetak_info()`.

## Operator Overloading dengan Trait

Rust menggunakan trait untuk menyediakan perilaku operator pada berbagai tipe data.

Sebagai contoh, operator penjumlahan (`+`) berhubungan dengan trait `std::ops::Add`.

Dengan mengimplementasikan trait tersebut, kita dapat menentukan bagaimana dua instance dari `struct` dijumlahkan.

Contoh:

```rust
use std::ops::Add;

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = Point { x: 3, y: 4 };

    let hasil = p1 + p2;

    println!("{:?}", hasil);
}
```

Pada implementasi tersebut, kita menentukan bahwa hasil operasi penjumlahan dua objek `Point` adalah objek `Point` lainnya.

Perhatikan bagian berikut:

```rust
type Output = Point;
```

Bagian tersebut merupakan *associated type* yang menentukan tipe hasil dari operasi penjumlahan.

Method `add()` kemudian menjumlahkan nilai koordinat `x` dan `y` dari kedua objek.

Hasilnya:

```text
Point { x: 4, y: 6 }
```

Dengan cara ini, operator bawaan Rust dapat digunakan pada tipe buatan sendiri sesuai perilaku yang kita definisikan.

## Kesimpulan

Trait merupakan salah satu konsep fundamental dalam bahasa pemrograman Rust. Fitur ini membantu kita mendefinisikan perilaku yang dapat digunakan bersama oleh berbagai tipe data.

Beberapa hal yang telah dipelajari:

- Membuat trait menggunakan keyword `trait`.
- Menerapkan trait pada `struct` menggunakan `impl`.
- Menyediakan implementasi default pada method trait.
- Menggunakan trait bound untuk membatasi tipe generik.
- Menggabungkan beberapa trait bound dengan operator `+`.
- Memanfaatkan trait untuk melakukan operator overloading.

Dengan memahami trait, kita dapat membangun program Rust yang lebih modular, fleksibel, dan mudah dikembangkan.

Pada pembahasan selanjutnya, kita akan mempelajari **Module & Package** untuk memahami bagaimana mengorganisasi kode Rust menggunakan `mod`, `use`, dan `crate`.

Selamat belajar Rust!
