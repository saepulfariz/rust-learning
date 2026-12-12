# Belajar Rust Dasar #15: Module & Package

## Daftar Isi

- [Pengenalan Module dan Package](#pengenalan-module-dan-package)
- [Membuat Module dengan `mod`](#membuat-module-dengan-mod)
- [Memisahkan Module ke File Terpisah](#memisahkan-module-ke-file-terpisah)
- [Sub-Module](#sub-module)
- [Mengenal Crate dan Package](#mengenal-crate-dan-package)
- [Menggunakan Crate Eksternal](#menggunakan-crate-eksternal)
- [Kesimpulan](#kesimpulan)

## Pengenalan Module dan Package

Ketika sebuah aplikasi Rust mulai berkembang, menempatkan seluruh kode dalam satu file bukanlah pilihan yang ideal. Kode akan semakin sulit dibaca, dipelihara, dan dikembangkan.

Rust menyediakan sistem modular untuk membantu kita mengorganisasi kode menjadi beberapa bagian yang lebih terstruktur.

Sebelum memulai, ada beberapa konsep penting yang perlu dipahami:

- **Module (`mod`)**: Digunakan untuk mengelompokkan fungsi, `struct`, `enum`, konstanta, dan item lainnya.
- **Crate**: Unit kompilasi dalam Rust. Crate dapat berupa aplikasi executable (*binary*) atau *library*.
- **Package**: Sekumpulan crate yang dikelola menggunakan satu file konfigurasi `Cargo.toml`.
- **Cargo**: Tool yang digunakan untuk membuat project, mengelola dependency, melakukan build, dan menjalankan aplikasi Rust.

Dengan memahami konsep tersebut, kita dapat membangun aplikasi Rust yang lebih terorganisasi dan mudah dikembangkan.

## Membuat Module dengan `mod`

Rust menyediakan keyword `mod` untuk mendefinisikan module.

Berikut contoh sederhana module yang berisi dua fungsi matematika:

```rust
mod math {
    pub fn tambah(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn kali(a: i32, b: i32) -> i32 {
        a * b
    }
}

fn main() {
    let hasil = math::tambah(3, 4);

    println!("Hasil tambah: {}", hasil);
}
```

Pada contoh tersebut, kita membuat module bernama `math` yang memiliki dua fungsi:

- `tambah()`: Menjumlahkan dua bilangan.
- `kali()`: Mengalikan dua bilangan.

Keyword `pub` digunakan untuk membuat fungsi dapat diakses dari luar module.

Untuk memanggil fungsi yang berada di dalam module, kita menggunakan operator path `::`.

Contohnya:

```rust
math::tambah(3, 4);
math::kali(5, 6);
```

## Memisahkan Module ke File Terpisah

Selain mendefinisikan module langsung di dalam file, Rust juga memungkinkan kita memisahkannya ke file yang berbeda.

Cara ini membuat struktur project lebih bersih dan memudahkan pengelolaan kode.

Misalnya, kita memiliki struktur project berikut:

```text
src/
├── main.rs
└── math.rs
```

File `src/main.rs`:

```rust
mod math;

fn main() {
    let hasil = math::kali(5, 6);

    println!("Hasil kali: {}", hasil);
}
```

File `src/math.rs`:

```rust
pub fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

pub fn kali(a: i32, b: i32) -> i32 {
    a * b
}
```

Deklarasi `mod math;` memberi tahu Rust bahwa module `math` didefinisikan dalam file terpisah.

Dengan pendekatan ini, kita dapat memisahkan tanggung jawab setiap bagian program tanpa kehilangan kemampuan untuk saling mengakses fungsi yang diperlukan.

## Sub-Module

Module juga dapat memiliki module lain di dalamnya. Konsep ini dikenal sebagai **sub-module**.

Sebagai contoh, kita ingin membuat module `utils` yang memiliki sub-module bernama `string_utils`.

Struktur project:

```text
src/
├── main.rs
└── utils/
    ├── mod.rs
    └── string_utils.rs
```

File `src/main.rs`:

```rust
mod utils;

fn main() {
    utils::string_utils::cetak("Halo Rust!");
}
```

File `src/utils/mod.rs`:

```rust
pub mod string_utils;
```

File `src/utils/string_utils.rs`:

```rust
pub fn cetak(text: &str) {
    println!("{}", text);
}
```

Penjelasan:

- `mod utils;` mendaftarkan module utama `utils`.
- `pub mod string_utils;` mendeklarasikan sub-module sekaligus membuatnya dapat diakses dari luar module `utils`.
- Fungsi `cetak()` dibuat menggunakan `pub` agar bisa dipanggil dari module lain.

Untuk mengakses fungsi tersebut, kita menggunakan path:

```rust
utils::string_utils::cetak("Halo Rust!");
```

Dengan struktur bertingkat, kita dapat mengelompokkan kode berdasarkan fungsinya masing-masing.

## Mengenal Crate dan Package

Dalam pengembangan aplikasi Rust, **crate** dan **package** merupakan dua konsep yang saling berkaitan tetapi memiliki fungsi berbeda.

### 1. Crate

Crate merupakan unit dasar yang dikompilasi oleh Rust.

Ada dua jenis crate:

- **Binary crate**: Menghasilkan program yang dapat dijalankan.
- **Library crate**: Menyediakan kode yang dapat digunakan oleh crate lain.

### 2. Package

Package merupakan kumpulan crate yang dikelola melalui Cargo.

Setiap package memiliki file konfigurasi `Cargo.toml` yang berisi informasi project dan dependency.

Untuk membuat project binary baru, jalankan:

```bash
cargo new hello
```

Struktur dasarnya:

```text
hello/
├── Cargo.toml
└── src/
    └── main.rs
```

Sementara itu, untuk membuat project library, gunakan:

```bash
cargo new mylib --lib
```

Strukturnya:

```text
mylib/
├── Cargo.toml
└── src/
    └── lib.rs
```

File `main.rs` merupakan titik masuk aplikasi binary, sedangkan `lib.rs` menjadi titik masuk library crate.

## Menggunakan Crate Eksternal

Rust memiliki ekosistem library yang dapat digunakan melalui repository `crates.io`.

Untuk menggunakan library dari pihak lain, kita perlu menambahkan dependency ke dalam file `Cargo.toml`.

Sebagai contoh, kita akan menggunakan crate `rand` untuk menghasilkan angka acak.

File `Cargo.toml`:

```toml
[dependencies]
rand = "0.8"
```

Setelah dependency ditambahkan, kita dapat menggunakannya di dalam program.

File `src/main.rs`:

```rust
use rand::Rng;

fn main() {
    let mut rng = rand::thread_rng();

    let angka: i32 = rng.gen_range(1..=10);

    println!("Angka acak: {}", angka);
}
```

Penjelasan:

- `use rand::Rng;` mengimpor trait `Rng` agar metode pembangkit angka acak dapat digunakan.
- `rand::thread_rng()` mendapatkan generator angka acak yang digunakan oleh thread saat ini.
- `gen_range(1..=10)` menghasilkan angka dalam rentang `1` sampai `10`, termasuk kedua batasnya.

Setelah dependency ditambahkan, Cargo akan menangani proses pengunduhan dan pengelolaannya secara otomatis.

Untuk mengunduh dependency dan memperbarui file lock, kita juga dapat menjalankan:

```bash
cargo build
```

## Kesimpulan

Sistem module dan package merupakan bagian penting dalam pengembangan aplikasi Rust.

Dari pembahasan ini, kita telah mempelajari beberapa hal:

- Membuat module menggunakan keyword `mod`.
- Mengatur akses fungsi menggunakan keyword `pub`.
- Memisahkan module ke file tersendiri.
- Membuat sub-module untuk struktur kode bertingkat.
- Memahami perbedaan crate dan package.
- Menggunakan library eksternal melalui Cargo.

Dengan menerapkan sistem modular, kode Rust menjadi lebih mudah dibaca, dirawat, diuji, dan dikembangkan.

Pemahaman mengenai module dan package juga menjadi fondasi penting sebelum membangun aplikasi Rust dengan struktur yang lebih kompleks.

Selanjutnya: Kita dapat mempelajari **Error Handling** di Rust, termasuk `panic!`, `unwrap()`, `expect()`, dan operator `?`.
