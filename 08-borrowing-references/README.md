# Belajar Rust Dasar #8: Borrowing & References

## Daftar Isi

- [Pendahuluan](#pendahuluan)
- [1. Apa Itu Reference?](#1-apa-itu-reference)
- [2. Mutable Reference](#2-mutable-reference)
- [3. Aturan Borrowing](#3-aturan-borrowing)
- [4. Dangling References](#4-dangling-references)
- [5. Kesimpulan](#5-kesimpulan)

## Pendahuluan

Pada materi sebelumnya, kita telah mempelajari konsep **Ownership** dalam bahasa pemrograman Rust.

Ownership merupakan sistem kepemilikan data yang memastikan setiap nilai memiliki satu pemilik utama. Ketika ownership dipindahkan, pemilik sebelumnya tidak lagi dapat menggunakan nilai tersebut.

Namun, terkadang kita hanya ingin menggunakan data tanpa harus mengambil alih kepemilikannya.

Rust menyediakan dua konsep untuk kebutuhan tersebut, yaitu:

- **Borrowing**: Meminjam data tanpa memindahkan ownership.
- **References**: Referensi yang memungkinkan kita mengakses data milik variabel lain.

Dengan konsep ini, kita dapat menggunakan data secara fleksibel tanpa mengorbankan keamanan memori.

## 1. Apa Itu Reference?

**Reference** adalah cara untuk mengakses suatu nilai tanpa mengambil ownership dari pemilik aslinya.

Dalam Rust, reference menggunakan simbol `&`.

Contoh:

```rust
fn main() {
    let s1 = String::from("hello");

    cetak(&s1);

    println!("Masih bisa menggunakan s1: {}", s1);
}

fn cetak(s: &String) {
    println!("Isi: {}", s);
}
```

Penjelasan:

- Variabel `s1` memiliki sebuah `String`.
- Fungsi `cetak()` menerima reference melalui parameter `&String`.
- Pemanggilan `cetak(&s1)` hanya meminjam data.
- Ownership tetap dimiliki oleh `s1`.
- Setelah fungsi selesai dijalankan, `s1` tetap dapat digunakan.

Dengan demikian, kita tidak perlu memindahkan ownership hanya untuk membaca sebuah nilai.

## 2. Mutable Reference

Secara default, reference di Rust bersifat **immutable**. Artinya, data yang dipinjam tidak dapat diubah melalui reference tersebut.

Jika kita ingin meminjam sekaligus mengubah data, kita dapat menggunakan **Mutable Reference** dengan simbol `&mut`.

Contoh:

```rust
fn main() {
    let mut s = String::from("hello");

    ubah(&mut s);

    println!("Setelah diubah: {}", s);
}

fn ubah(teks: &mut String) {
    teks.push_str(" world");
}
```

Penjelasan:

- `let mut s` membuat variabel yang nilainya dapat diubah.
- `&mut s` membuat mutable reference.
- Fungsi `ubah()` menerima data melalui mutable reference.
- `push_str()` menambahkan teks `" world"` ke dalam `String`.
- Setelah fungsi selesai, perubahan tetap terlihat pada variabel `s`.

Output:

```text
Setelah diubah: hello world
```

Mutable reference berguna ketika kita ingin membuat fungsi yang dapat memodifikasi data tanpa mengambil ownership.

## 3. Aturan Borrowing

Rust memiliki aturan borrowing yang ketat untuk mencegah konflik akses data dan masalah keamanan memori.

Ada dua aturan utama yang perlu dipahami:

1. Kita dapat memiliki beberapa immutable reference terhadap data yang sama secara bersamaan.
2. Kita hanya dapat memiliki satu mutable reference pada suatu waktu, dan mutable reference tidak boleh aktif bersamaan dengan immutable reference.

Contoh immutable reference:

```rust
fn main() {
    let s = String::from("data");

    let r1 = &s;
    let r2 = &s;

    println!("{}, {}", r1, r2);
}
```

Kode tersebut diperbolehkan karena terdapat dua immutable reference yang hanya membaca data.

Contoh konflik borrowing:

```rust
fn main() {
    let mut s = String::from("data");

    let r1 = &s;
    let r2 = &s;

    // Tidak diperbolehkan ketika r1 dan r2 masih digunakan.
    // let r3 = &mut s;

    println!("{}, {}", r1, r2);
}
```

Rust tidak mengizinkan mutable reference aktif bersamaan dengan immutable reference yang masih digunakan.

Aturan ini membantu mencegah kondisi ketika satu bagian program membaca data sementara bagian lain mengubahnya secara bersamaan.

## 4. Dangling References

**Dangling reference** adalah referensi yang menunjuk ke data yang sudah tidak tersedia atau masa hidup datanya telah berakhir.

Rust mencegah kondisi ini melalui pemeriksaan pada saat kompilasi.

Contoh kode yang tidak valid:

```rust
fn buat_ref() -> &String {
    let s = String::from("halo");

    &s
}
```

Kode tersebut tidak dapat dikompilasi karena:

1. Variabel `s` dibuat di dalam fungsi.
2. Ketika fungsi selesai, variabel `s` akan keluar dari scope.
3. Data yang dimiliki `s` akan dibebaskan.
4. Reference yang dikembalikan berpotensi menunjuk ke data yang sudah tidak valid.

Jika kita ingin mengembalikan `String` dari fungsi, kita dapat mengembalikan nilainya secara langsung.

Contoh:

```rust
fn buat_string() -> String {
    let s = String::from("halo");

    s
}

fn main() {
    let hasil = buat_string();

    println!("{}", hasil);
}
```

Dengan cara ini, ownership `String` berpindah ke pemanggil fungsi sehingga data tetap valid.

## 5. Kesimpulan

Pada materi ini, kita telah mempelajari konsep Borrowing dan References dalam bahasa pemrograman Rust.

Beberapa hal penting yang perlu diingat:

- Reference menggunakan simbol `&`.
- Immutable reference digunakan untuk membaca data tanpa mengambil ownership.
- Mutable reference menggunakan `&mut` dan memungkinkan perubahan data.
- Beberapa immutable reference dapat digunakan secara bersamaan.
- Mutable reference tidak boleh aktif bersamaan dengan reference lain yang bertentangan.
- Rust mencegah dangling reference melalui pemeriksaan compiler.

Borrowing merupakan salah satu konsep penting dalam Rust karena memungkinkan kita menggunakan dan memodifikasi data secara aman tanpa harus selalu memindahkan ownership.

Pada materi selanjutnya, kita dapat mempelajari **Slices dan String** untuk memahami cara mengakses bagian tertentu dari data dalam Rust.

Selamat belajar Rust! 🚀
