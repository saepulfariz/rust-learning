# Belajar Rust Dasar #16: Error Handling

## Daftar Isi

- [Mengenal Error Handling](#mengenal-error-handling)
- [1. Unrecoverable Error dengan `panic!`](#1-unrecoverable-error-dengan-panic)
- [2. Recoverable Error dengan `Result`](#2-recoverable-error-dengan-result)
- [3. Menggunakan `unwrap()` dan `expect()`](#3-menggunakan-unwrap-dan-expect)
- [4. Menggunakan Operator `?`](#4-menggunakan-operator-)
- [5. Memilih `panic!` atau `Result`](#5-memilih-panic-atau-result)
- [Kesimpulan](#kesimpulan)

## Mengenal Error Handling

Dalam pengembangan aplikasi, kesalahan atau error merupakan sesuatu yang tidak dapat dihindari. Contohnya adalah ketika aplikasi mencoba membaca file yang tidak tersedia, menerima input yang tidak sesuai, atau mengalami kegagalan saat berkomunikasi dengan jaringan.

Rust menyediakan mekanisme **error handling** untuk membantu programmer mengelola kondisi tersebut dengan aman.

Secara umum, Rust membagi error menjadi dua jenis:

- **Unrecoverable Error**: Kesalahan serius yang menyebabkan program tidak dapat melanjutkan proses secara normal.
- **Recoverable Error**: Kesalahan yang masih memungkinkan untuk ditangani sehingga aplikasi dapat melanjutkan eksekusinya.

Mari pelajari masing-masing mekanisme tersebut.

## 1. Unrecoverable Error dengan `panic!`

Rust menyediakan macro `panic!` untuk menangani kondisi yang dianggap fatal.

Ketika macro ini dijalankan, program akan menghentikan prosesnya dan menampilkan informasi mengenai penyebab panic.

Contoh:

```rust
fn main() {
    panic!("Aplikasi mengalami kesalahan fatal!");
}
```

Ketika kode dijalankan, program akan berhenti dan menampilkan pesan panic.

Penggunaan `panic!` cocok untuk kondisi yang menunjukkan adanya kesalahan serius dalam program dan tidak memungkinkan proses dilanjutkan dengan aman.

Namun, sebaiknya jangan menggunakan `panic!` untuk setiap kesalahan yang sebenarnya masih dapat ditangani.

## 2. Recoverable Error dengan `Result`

Untuk kesalahan yang masih bisa ditangani, Rust menyediakan enum `Result<T, E>`.

Enum ini memiliki dua kemungkinan nilai:

- `Ok(T)`: Menunjukkan operasi berhasil dan membawa nilai hasil.
- `Err(E)`: Menunjukkan operasi gagal dan membawa informasi error.

Salah satu contoh penggunaannya adalah ketika membuka file.

```rust
use std::fs::File;

fn main() {
    let file = File::open("data.txt");

    match file {
        Ok(_file) => {
            println!("File berhasil dibuka");
        }
        Err(error) => {
            println!("Gagal membuka file: {}", error);
        }
    }
}
```

Pada contoh tersebut, `File::open()` menghasilkan sebuah nilai `Result`.

Jika file berhasil ditemukan dan dibuka, hasilnya berupa `Ok`.

Sebaliknya, jika terjadi kegagalan, hasilnya berupa `Err` yang berisi informasi penyebab kesalahan.

Dengan menggunakan `match`, kita dapat menentukan tindakan yang harus dilakukan berdasarkan hasil operasi.

## 3. Menggunakan `unwrap()` dan `expect()`

Selain menggunakan `match`, Rust menyediakan beberapa method untuk mengambil nilai dari `Result`.

Dua method yang sering digunakan adalah `unwrap()` dan `expect()`.

### Menggunakan `unwrap()`

Method `unwrap()` akan mengambil nilai ketika hasilnya `Ok`.

Jika hasilnya `Err`, program akan mengalami panic.

Contoh:

```rust
use std::fs::File;

fn main() {
    let file = File::open("data.txt").unwrap();

    println!("File berhasil dibuka: {:?}", file);
}
```

Apabila file tidak ditemukan atau gagal dibuka, program akan berhenti karena `unwrap()` memicu panic.

### Menggunakan `expect()`

Method `expect()` memiliki perilaku yang hampir sama dengan `unwrap()`.

Perbedaannya, kita dapat memberikan pesan khusus ketika terjadi kesalahan.

Contoh:

```rust
use std::fs::File;

fn main() {
    let file = File::open("data.txt")
        .expect("Tidak dapat membuka file data.txt");

    println!("File berhasil dibuka: {:?}", file);
}
```

Dengan `expect()`, pesan error menjadi lebih informatif sehingga memudahkan proses debugging.

> **Catatan:** `unwrap()` dan `expect()` sebaiknya digunakan ketika kegagalan memang dianggap tidak dapat diterima. Untuk error yang perlu ditangani secara normal, lebih baik gunakan `match` atau mekanisme penanganan `Result` lainnya.

## 4. Menggunakan Operator `?`

Rust memiliki operator `?` yang mempermudah proses meneruskan error dari sebuah fungsi.

Cara kerjanya:

- Jika hasil operasi berupa `Ok`, nilai di dalamnya akan diambil.
- Jika hasil operasi berupa `Err`, error tersebut langsung dikembalikan dari fungsi.

Operator ini biasanya digunakan pada fungsi yang mengembalikan `Result`.

Contoh:

```rust
use std::fs::File;
use std::io::{self, Read};

fn baca_file() -> Result<String, io::Error> {
    let mut file = File::open("data.txt")?;

    let mut isi = String::new();

    file.read_to_string(&mut isi)?;

    Ok(isi)
}

fn main() {
    match baca_file() {
        Ok(teks) => {
            println!("Isi file:\n{}", teks);
        }
        Err(error) => {
            println!("Gagal membaca file: {}", error);
        }
    }
}
```

Pada fungsi `baca_file()`, terdapat dua operasi yang berpotensi menghasilkan error:

1. Membuka file menggunakan `File::open()`.
2. Membaca isi file menggunakan `read_to_string()`.

Keduanya menggunakan operator `?`.

Jika salah satu operasi gagal, fungsi akan langsung mengembalikan error kepada pemanggilnya.

Jika semua operasi berhasil, fungsi akan menghasilkan `Ok(isi)`.

Penggunaan operator `?` membuat kode lebih ringkas karena kita tidak perlu menuliskan pemeriksaan `match` berulang kali.

## 5. Memilih `panic!` atau `Result`

Kapan sebaiknya menggunakan `panic!` dan kapan menggunakan `Result`?

Berikut panduan sederhananya:

### Gunakan `panic!`

Pilih `panic!` ketika:

- Terjadi kondisi fatal yang tidak memungkinkan program melanjutkan proses.
- Program menemukan kondisi yang seharusnya tidak pernah terjadi.
- Melanjutkan proses justru dapat menyebabkan hasil yang tidak valid atau tidak aman.

### Gunakan `Result`

Pilih `Result` ketika:

- Operasi memiliki kemungkinan gagal yang wajar.
- Kesalahan masih dapat ditangani.
- Pemanggil fungsi perlu menentukan tindakan berdasarkan jenis error.
- Program diharapkan tetap berjalan meskipun suatu operasi gagal.

Contohnya, kegagalan membuka file biasanya lebih tepat ditangani menggunakan `Result` daripada langsung menghentikan seluruh aplikasi.

## Kesimpulan

Error handling merupakan bagian penting dalam pengembangan aplikasi menggunakan Rust.

Beberapa konsep yang sudah dipelajari:

- `panic!` digunakan untuk menghentikan program ketika terjadi kesalahan fatal.
- `Result<T, E>` digunakan untuk merepresentasikan operasi yang dapat berhasil maupun gagal.
- `unwrap()` digunakan untuk mengambil nilai dari `Ok`, tetapi akan memicu panic jika hasilnya `Err`.
- `expect()` memiliki fungsi serupa dengan `unwrap()`, tetapi memungkinkan kita memberikan pesan error sendiri.
- Operator `?` digunakan untuk meneruskan error secara praktis dari sebuah fungsi.

Dengan memahami mekanisme tersebut, kita dapat membangun aplikasi Rust yang lebih aman, terstruktur, dan mampu menangani berbagai kemungkinan kegagalan.

Pada pembahasan berikutnya, kita dapat mempelajari **Collection** di Rust, termasuk `Vector`, `HashMap`, dan `HashSet`.
