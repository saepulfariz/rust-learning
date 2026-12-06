# Belajar Rust Dasar #10: Struct

## Daftar Isi

- [Pengenalan Struct](#pengenalan-struct)
- [Membuat Struct Sederhana](#membuat-struct-sederhana)
- [Struct Mutable](#struct-mutable)
- [Shorthand Field Initialization](#shorthand-field-initialization)
- [Struct Update Syntax](#struct-update-syntax)
- [Tuple Struct](#tuple-struct)
- [Unit-Like Struct](#unit-like-struct)
- [Kesimpulan](#kesimpulan)

## Pengenalan Struct

Dalam pemrograman Rust, kita dapat membuat tipe data sendiri menggunakan fitur bernama **struct** (_structure_).

Struct memungkinkan kita menggabungkan beberapa nilai dengan tipe data berbeda ke dalam satu kelompok. Dengan begitu, data yang saling berhubungan dapat dikelola sebagai satu kesatuan.

Sebagai contoh, informasi seseorang dapat terdiri dari nama, umur, dan status aktif. Daripada menyimpan setiap informasi dalam variabel terpisah, kita bisa menggabungkannya menggunakan struct.

Struct juga membantu membuat program lebih terstruktur, mudah dipahami, dan mudah dikembangkan.

## Membuat Struct Sederhana

Untuk membuat struct, gunakan keyword `struct`, kemudian tentukan nama dan field yang dibutuhkan.

Contoh:

```rust
struct Person {
    name: String,
    age: u32,
    is_active: bool,
}

fn main() {
    let user = Person {
        name: String::from("Andi"),
        age: 25,
        is_active: true,
    };

    println!(
        "Nama: {}, Umur: {}, Aktif: {}",
        user.name,
        user.age,
        user.is_active
    );
}
```

Pada contoh tersebut, struct `Person` mempunyai tiga field:

- `name` dengan tipe `String`.
- `age` dengan tipe `u32`.
- `is_active` dengan tipe `bool`.

Untuk membuat objek atau instance dari struct, kita perlu memberikan nilai pada setiap field.

Kita juga dapat mengambil nilai suatu field menggunakan operator titik (`.`), seperti `user.name` atau `user.age`.

## Struct Mutable

Secara default, variabel di Rust bersifat immutable. Jika ingin mengubah nilai field pada sebuah instance struct, deklarasikan variabel menggunakan keyword `mut`.

Contoh:

```rust
struct Person {
    name: String,
    age: u32,
    is_active: bool,
}

fn main() {
    let mut user = Person {
        name: String::from("Budi"),
        age: 30,
        is_active: false,
    };

    user.age = 31;

    println!("Umur terbaru: {}", user.age);
}
```

Keyword `mut` memungkinkan kita mengubah nilai field melalui instance tersebut.

Pada contoh di atas, nilai `age` awalnya adalah `30`, kemudian diubah menjadi `31`.

Perlu diperhatikan bahwa mutabilitas berlaku pada binding variabel instance secara keseluruhan, bukan ditentukan satu per satu pada setiap field.

## Shorthand Field Initialization

Rust menyediakan cara singkat untuk menginisialisasi field struct ketika nama variabel dan nama field sama.

Cara ini disebut **shorthand field initialization**.

Contoh:

```rust
struct Person {
    name: String,
    age: u32,
}

fn main() {
    let name = String::from("Citra");
    let age = 22;

    let user = Person { name, age };

    println!("{} berusia {}", user.name, user.age);
}
```

Tanpa shorthand, kita harus menuliskan:

```rust
let user = Person {
    name: name,
    age: age,
};
```

Dengan shorthand, penulisannya menjadi lebih ringkas:

```rust
let user = Person { name, age };
```

Kedua bentuk tersebut memiliki fungsi yang sama.

## Struct Update Syntax

Rust memiliki fitur bernama **struct update syntax** yang memungkinkan kita membuat instance baru dengan menggunakan sebagian nilai dari instance sebelumnya.

Fitur ini menggunakan operator `..`.

Contoh:

```rust
struct Person {
    name: String,
    age: u32,
    is_active: bool,
}

fn main() {
    let user1 = Person {
        name: String::from("Dewi"),
        age: 27,
        is_active: true,
    };

    let user2 = Person {
        name: String::from("Eka"),
        ..user1
    };

    println!("{} berusia {}", user2.name, user2.age);
}
```

Pada contoh tersebut, `user2` mendapatkan:

- `name` dari nilai baru, yaitu `"Eka"`.
- `age` dari `user1`.
- `is_active` dari `user1`.

Rust akan menggunakan nilai dari instance sebelumnya untuk field yang tidak dituliskan secara eksplisit.

> **Catatan:** Penggunaan struct update syntax mengikuti aturan ownership Rust. Field yang memiliki tipe non-`Copy`, seperti `String`, dapat berpindah kepemilikan ketika digunakan dalam proses ini.

## Tuple Struct

Selain struct dengan nama field, Rust juga mendukung bentuk struct yang menggunakan tuple.

Bentuk ini disebut **tuple struct**.

Tuple struct cocok digunakan ketika kita ingin mengelompokkan beberapa nilai tanpa perlu memberikan nama pada setiap field.

Contoh:

```rust
struct Color(i32, i32, i32);

fn main() {
    let black = Color(0, 0, 0);

    println!(
        "Warna: {}, {}, {}",
        black.0,
        black.1,
        black.2
    );
}
```

Pada contoh tersebut, `Color` memiliki tiga field dengan tipe `i32`.

Untuk mengakses nilainya, kita menggunakan indeks:

- `black.0` untuk nilai pertama.
- `black.1` untuk nilai kedua.
- `black.2` untuk nilai ketiga.

Meskipun bentuknya menyerupai tuple biasa, tuple struct tetap merupakan tipe data tersendiri.

## Unit-Like Struct

Rust juga memungkinkan kita membuat struct tanpa field. Bentuk ini dikenal sebagai **unit-like struct**.

Biasanya, unit-like struct digunakan untuk kebutuhan tertentu seperti _marker type_ atau implementasi trait.

Contoh:

```rust
struct Marker;

fn main() {
    let _marker = Marker;
}
```

Pada contoh tersebut, `Marker` merupakan struct tanpa field.

Kita dapat membuat instance-nya secara langsung menggunakan nama struct tersebut.

## Kesimpulan

Struct merupakan salah satu fitur penting dalam Rust yang digunakan untuk membuat tipe data sesuai kebutuhan program.

Beberapa konsep yang telah dipelajari:

- **Struct sederhana** untuk mengelompokkan beberapa field.
- **Struct mutable** untuk memungkinkan perubahan nilai field.
- **Shorthand field initialization** untuk mempersingkat proses inisialisasi.
- **Struct update syntax** untuk menggunakan kembali nilai dari instance lain.
- **Tuple struct** untuk membuat struct tanpa nama field.
- **Unit-like struct** untuk membuat struct tanpa field.

Dengan memahami struct, kita dapat membangun program Rust yang memiliki struktur data lebih jelas dan terorganisir.

Pada pembahasan selanjutnya, kita dapat melanjutkan ke materi **Enum dan Pattern Matching** untuk mempelajari cara membuat tipe data dengan beberapa kemungkinan varian.

Selamat belajar Rust!
