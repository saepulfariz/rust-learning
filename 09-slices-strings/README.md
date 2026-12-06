# Belajar Rust Dasar #9: Slice & String

## Daftar Isi

- [Pendahuluan](#pendahuluan)
- [1. String Slice (`&str`)](#1-string-slice-str)
- [2. String (`String`)](#2-string-string)
- [3. Perbedaan `String` dan `&str`](#3-perbedaan-string-dan-str)
- [4. Slice pada Array](#4-slice-pada-array)
- [5. Kesimpulan](#5-kesimpulan)

## Pendahuluan

Rust menyediakan beberapa tipe data untuk menangani teks dan kumpulan data. Dua tipe string yang paling sering digunakan adalah `String` dan `&str`.

Selain itu, Rust memiliki fitur **slice**, yaitu mekanisme untuk mengakses sebagian elemen dari sebuah koleksi tanpa harus membuat salinan seluruh data.

Memahami ketiga konsep ini penting karena berkaitan erat dengan ownership, borrowing, dan references dalam Rust.

## 1. String Slice (`&str`)

`&str` merupakan tipe data yang digunakan untuk mereferensikan teks. String slice tidak memiliki data teks secara langsung, melainkan meminjam data dari sumber lain.

Contoh penggunaan:

```rust
fn main() {
    let teks: &str = "Belajar Rust";

    println!("{}", teks);
}
```

String literal seperti `"Belajar Rust"` dapat langsung digunakan sebagai `&str`.

Kita juga dapat mengambil sebagian teks menggunakan range:

```rust
fn main() {
    let teks = String::from("Programming");

    let bagian = &teks[0..7];

    println!("Hasil slice: {}", bagian);
}
```

Output:

```text
Hasil slice: Program
```

Range `0..7` mengambil byte dari indeks `0` sampai sebelum indeks `7`.

> **Catatan:** Rust menggunakan UTF-8 untuk menyimpan string. Karena itu, indeks slice string harus berada pada batas karakter UTF-8 yang valid. Indeks byte tidak selalu sama dengan jumlah karakter.

## 2. String (`String`)

`String` merupakan tipe string yang memiliki datanya sendiri (*owned string*). Data string ini dialokasikan secara dinamis di heap dan ukurannya dapat bertambah atau berkurang.

Contoh:

```rust
fn main() {
    let mut teks = String::from("Halo");

    teks.push_str(", Rust!");

    println!("{}", teks);
}
```

Output:

```text
Halo, Rust!
```

Beberapa method yang sering digunakan untuk memodifikasi `String`:

| Method | Kegunaan |
| --- | --- |
| `push_str()` | Menambahkan teks |
| `push()` | Menambahkan satu karakter |
| `len()` | Mengambil panjang dalam byte |
| `clear()` | Menghapus seluruh isi string |
| `is_empty()` | Memeriksa apakah string kosong |

Karena `String` memiliki data sendiri, kita dapat mengubah isinya selama variabel dideklarasikan menggunakan `mut`.

## 3. Perbedaan `String` dan `&str`

Walaupun sama-sama digunakan untuk menangani teks, `String` dan `&str` memiliki karakteristik berbeda.

| Aspek | `String` | `&str` |
| --- | --- | --- |
| Ownership | Memiliki data sendiri | Meminjam data |
| Penyimpanan | Data berada di heap | Referensi ke teks |
| Mutable | Bisa dimodifikasi jika menggunakan `mut` | Tidak dapat dimodifikasi melalui referensi biasa |
| Ukuran | Dapat berubah | Mengikuti rentang data yang direferensikan |
| Penggunaan | Membuat dan mengelola teks | Membaca atau menerima referensi teks |

Salah satu praktik yang umum adalah menggunakan `&str` sebagai parameter fungsi agar fungsi dapat menerima berbagai sumber teks.

Contoh:

```rust
fn sapa(nama: &str) {
    println!("Halo, {}!", nama);
}

fn main() {
    let nama = String::from("Andi");

    sapa(&nama);
    sapa("Budi");
}
```

Output:

```text
Halo, Andi!
Halo, Budi!
```

Fungsi `sapa()` dapat menerima referensi dari `String` maupun string literal karena keduanya dapat digunakan sebagai `&str`.

## 4. Slice pada Array

Slice tidak hanya digunakan pada string, tetapi juga dapat diterapkan pada array.

Dengan slice, kita dapat mengakses sebagian elemen array tanpa membuat array baru.

Contoh:

```rust
fn main() {
    let angka = [10, 20, 30, 40, 50];

    let bagian = &angka[1..4];

    for nilai in bagian {
        println!("{}", nilai);
    }
}
```

Output:

```text
20
30
40
```

Penjelasan:

- `angka[1..4]` mengambil elemen mulai indeks `1`.
- Indeks `4` tidak ikut diambil.
- Hasilnya adalah elemen `20`, `30`, dan `40`.
- Operator `&` digunakan untuk meminjam bagian dari array.

Beberapa bentuk range yang dapat digunakan:

| Range | Keterangan |
| --- | --- |
| `0..3` | Indeks `0` sampai sebelum `3` |
| `2..5` | Indeks `2` sampai sebelum `5` |
| `..3` | Dari awal sampai sebelum indeks `3` |
| `2..` | Dari indeks `2` sampai akhir |
| `..` | Seluruh elemen |

## 5. Kesimpulan

Pada materi ini kita telah mempelajari beberapa konsep penting dalam Rust:

- `&str` digunakan untuk mereferensikan teks tanpa mengambil ownership data.
- `String` merupakan tipe string yang memiliki data sendiri dan dapat dimodifikasi.
- Slice memungkinkan kita mengakses sebagian data tanpa harus menyalin seluruh koleksi.
- Slice dapat diterapkan pada string maupun array.
- Penggunaan `&str` sebagai parameter fungsi membuat fungsi lebih fleksibel dalam menerima data teks.

Konsep `String`, `&str`, dan slice merupakan bagian penting dari sistem ownership dan borrowing di Rust. Dengan memahaminya, kita dapat mengelola data secara lebih aman dan efisien.

Materi selanjutnya: **Struct** pada Rust.
