# Belajar Rust Dasar #12: Option & Result

## Daftar Isi

- [1. Mengenal Option dan Result](#1-mengenal-option-dan-result)
- [2. Option](#2-option)
  - [Contoh Penggunaan Option](#contoh-penggunaan-option)
  - [Menggunakan Option dengan `if let`](#menggunakan-option-dengan-if-let)
- [3. Result](#3-result)
  - [Contoh Penggunaan Result](#contoh-penggunaan-result)
- [4. Operator `?`](#4-operator-)
  - [Contoh Penggunaan Operator `?`](#contoh-penggunaan-operator-)
- [5. Kesimpulan](#5-kesimpulan)

## 1. Mengenal Option dan Result

Dalam Rust, kita sudah mempelajari enum dan pattern matching. Kedua fitur tersebut menjadi dasar untuk memahami dua tipe data penting yang disediakan Rust, yaitu `Option` dan `Result`.

Keduanya sering digunakan untuk menangani kondisi khusus dalam program:

- `Option` digunakan ketika sebuah nilai mungkin tersedia atau mungkin tidak tersedia.
- `Result` digunakan untuk menangani operasi yang bisa berhasil maupun mengalami kegagalan.

Rust menggunakan pendekatan ini agar kemungkinan nilai kosong dan kesalahan dapat ditangani secara eksplisit oleh programmer.

## 2. Option

`Option` merupakan enum bawaan Rust yang digunakan untuk merepresentasikan nilai yang mungkin tersedia atau tidak tersedia.

Secara sederhana, definisi `Option` adalah:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

Terdapat dua varian utama:

- `Some(T)`: Menandakan bahwa sebuah nilai tersedia.
- `None`: Menandakan bahwa tidak ada nilai.

Huruf `T` merupakan *generic type* yang memungkinkan `Option` menyimpan berbagai jenis tipe data.

### Contoh Penggunaan Option

```rust
fn main() {
    let angka: Option<i32> = Some(10);
    let kosong: Option<i32> = None;

    match angka {
        Some(n) => println!("Angka: {}", n),
        None => println!("Tidak ada angka"),
    }

    match kosong {
        Some(n) => println!("Angka: {}", n),
        None => println!("Nilai kosong"),
    }
}
```

Pada contoh tersebut, kita membuat dua variabel:

- `angka` berisi `Some(10)`, artinya terdapat nilai berupa angka `10`.
- `kosong` berisi `None`, artinya tidak terdapat nilai.

Dengan menggunakan `match`, kita dapat memeriksa kedua kemungkinan tersebut.

Rust memastikan bahwa setiap kemungkinan varian ditangani ketika menggunakan `match` secara lengkap.

### Menggunakan Option dengan `if let`

Jika hanya ingin memeriksa apakah sebuah nilai tersedia, kita dapat menggunakan `if let`.

Contoh:

```rust
fn main() {
    let nama: Option<&str> = Some("Rustacean");

    if let Some(n) = nama {
        println!("Halo, {}", n);
    }
}
```

Pada kode tersebut, `if let` akan menjalankan blok kode ketika `nama` memiliki nilai `Some`.

Nilai yang tersimpan di dalam `Some` kemudian dimasukkan ke variabel `n`.

Jika nilainya `None`, blok tersebut tidak dijalankan.

## 3. Result

Selain `Option`, Rust juga menyediakan enum bawaan bernama `Result`.

`Result` digunakan untuk merepresentasikan hasil suatu operasi yang memiliki dua kemungkinan, yaitu berhasil atau gagal.

Secara umum, definisinya adalah:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

Terdapat dua varian:

- `Ok(T)`: Menandakan operasi berhasil dan membawa nilai hasil.
- `Err(E)`: Menandakan operasi gagal dan membawa informasi error.

`T` merupakan tipe data hasil operasi, sedangkan `E` merupakan tipe data untuk informasi kesalahan.

### Contoh Penggunaan Result

Kita akan membuat fungsi pembagian sederhana.

```rust
fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Tidak bisa membagi dengan nol"))
    } else {
        Ok(a / b)
    }
}

fn main() {
    let hasil = bagi(10, 2);
    let gagal = bagi(10, 0);

    match hasil {
        Ok(n) => println!("Hasil: {}", n),
        Err(e) => println!("Error: {}", e),
    }

    match gagal {
        Ok(n) => println!("Hasil: {}", n),
        Err(e) => println!("Error: {}", e),
    }
}
```

Penjelasan:

- Fungsi `bagi()` menerima dua parameter bertipe `i32`.
- Fungsi tersebut mengembalikan `Result<i32, String>`.
- Jika pembagi bernilai nol, fungsi mengembalikan `Err`.
- Jika pembagian berhasil, fungsi mengembalikan `Ok` yang berisi hasil perhitungan.

Dengan menggunakan `match`, kita dapat memisahkan penanganan kondisi berhasil dan gagal.

Pendekatan ini membuat penanganan error lebih jelas karena kemungkinan kegagalan menjadi bagian dari tipe kembalian fungsi.

## 4. Operator `?`

Rust memiliki operator khusus `?` yang dapat digunakan untuk menyederhanakan penanganan error.

Operator ini biasanya digunakan pada fungsi yang mengembalikan `Result`.

Cara kerjanya:

- Jika hasil berupa `Ok`, nilai di dalamnya akan diambil dan program melanjutkan eksekusi.
- Jika hasil berupa `Err`, error tersebut langsung dikembalikan dari fungsi pemanggil.

### Contoh Penggunaan Operator `?`

```rust
fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Tidak bisa membagi dengan nol"))
    } else {
        Ok(a / b)
    }
}

fn hitung() -> Result<(), String> {
    let n1 = bagi(10, 2)?;

    let n2 = bagi(20, 0)?;

    println!("Hasil total: {}", n1 + n2);

    Ok(())
}

fn main() {
    let res = hitung();

    println!("{:?}", res);
}
```

Perhatikan bagian berikut:

```rust
let n1 = bagi(10, 2)?;
let n2 = bagi(20, 0)?;
```

Pada pemanggilan pertama, fungsi `bagi()` menghasilkan `Ok(5)`. Nilai `5` kemudian disimpan ke variabel `n1`.

Pada pemanggilan kedua, fungsi menghasilkan `Err` karena pembagian dilakukan dengan nol.

Akibatnya, operator `?` langsung mengembalikan error dari fungsi `hitung()`.

Baris berikutnya tidak akan dijalankan karena fungsi sudah berhenti lebih awal.

> **Catatan:** Operator `?` hanya dapat digunakan dalam konteks yang mendukung pengembalian error, seperti fungsi yang mengembalikan `Result` (atau `Option`) dengan tipe error yang sesuai.

## 5. Kesimpulan

Pada materi ini, kita telah mempelajari dua enum bawaan Rust yang sangat penting, yaitu `Option` dan `Result`.

Berikut rangkuman pembelajarannya:

| Fitur | Fungsi |
| --- | --- |
| `Option` | Merepresentasikan nilai yang mungkin tersedia atau kosong. |
| `Some(T)` | Menyimpan nilai yang tersedia. |
| `None` | Menunjukkan bahwa nilai tidak tersedia. |
| `Result` | Merepresentasikan operasi yang berhasil atau gagal. |
| `Ok(T)` | Menyimpan hasil operasi yang berhasil. |
| `Err(E)` | Menyimpan informasi kesalahan. |
| `?` | Menyederhanakan pengembalian error dari fungsi. |

Dengan memahami `Option` dan `Result`, kita dapat membuat program Rust yang lebih aman dan terstruktur.

Kedua fitur ini juga membantu mengurangi kesalahan akibat nilai kosong dan membuat penanganan error menjadi lebih eksplisit.

Pada materi berikutnya, kita akan mempelajari **Generics** di Rust, yaitu teknik untuk membuat kode yang dapat digunakan dengan berbagai tipe data tanpa harus menulis implementasi berulang kali.

Selamat belajar Rust!
