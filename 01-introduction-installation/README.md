# 01 - Pengenalan dan Instalasi Rust

## Tujuan Pembelajaran

Setelah menyelesaikan materi ini, diharapkan dapat:

- Memahami apa itu bahasa pemrograman Rust.
- Mengetahui keunggulan dan penggunaan Rust.
- Memahami perbedaan `rustc` dan Cargo.
- Menginstal Rust di komputer.
- Memeriksa instalasi Rust.
- Membuat dan menjalankan program Rust pertama.

## 1. Mengenal Rust

Rust merupakan bahasa pemrograman yang berfokus pada performa, keamanan memori, dan keandalan program.

Rust banyak digunakan untuk pengembangan perangkat lunak yang membutuhkan efisiensi tinggi, seperti:

- System programming.
- Backend dan web services.
- Command-line applications (CLI).
- Embedded systems.
- Game engine dan tools pengembangan.

Salah satu karakteristik utama Rust adalah sistem pengelolaan memori melalui konsep **Ownership**, **Borrowing**, dan **Lifetimes**.

Rust memiliki mekanisme pemeriksaan memori saat proses kompilasi sehingga banyak kesalahan pengelolaan memori dapat diketahui sebelum program dijalankan.

## 2. Mengapa Belajar Rust?

Beberapa alasan mempelajari Rust:

### Performa Tinggi

Rust dikompilasi menjadi kode mesin sehingga dapat menghasilkan aplikasi dengan performa yang tinggi.

### Keamanan Memori

Rust memiliki sistem ownership dan borrow checker untuk membantu mencegah kesalahan pengelolaan memori.

### Pengembangan Modern

Rust menyediakan berbagai fitur modern seperti:

- Pattern matching.
- Generics.
- Traits.
- Error handling.
- Concurrency.
- Async programming.

### Ekosistem yang Berkembang

Rust memiliki package manager bernama **Cargo** dan ekosistem library yang disebut **Crates**.

## 3. Cara Menjalankan Rust

Ada dua pendekatan yang dapat digunakan untuk mencoba program Rust.

### 3.1 Rust Playground

Rust menyediakan lingkungan pemrograman online yang dapat digunakan tanpa memasang compiler di komputer.

Website: <https://play.rust-lang.org/>

Rust Playground cocok untuk mencoba potongan kode sederhana secara langsung melalui browser.

### 3.2 Menggunakan Rust Compiler dan Cargo

Untuk pengembangan lokal, Rust menyediakan beberapa tools utama:

| Tools    | Fungsi                                                         |
| -------- | -------------------------------------------------------------- |
| `rustc`  | Compiler untuk menerjemahkan kode Rust menjadi executable      |
| `cargo`  | Mengelola project, dependency, build, dan menjalankan aplikasi |
| `rustup` | Mengelola instalasi serta versi toolchain Rust                 |

Dalam pengembangan sehari-hari, Cargo biasanya menjadi tools utama yang digunakan.

## 4. Instalasi Rust

Rust dapat dipasang menggunakan `rustup`, yaitu tool resmi untuk instalasi dan pengelolaan toolchain Rust.

Panduan instalasi resmi: <https://www.rust-lang.org/tools/install>

### 4.1 Linux dan macOS

Jalankan perintah berikut melalui terminal:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Ikuti petunjuk instalasi yang ditampilkan sampai proses selesai.

Setelah instalasi, buka kembali terminal atau muat konfigurasi environment apabila diperlukan.

### 4.2 Windows

Untuk Windows:

1. Buka halaman instalasi Rust.
2. Unduh installer `rustup-init.exe`.
3. Jalankan installer.
4. Ikuti instruksi yang diberikan.
5. Pastikan komponen pendukung yang diperlukan sudah terpasang.

> **Catatan:** Pada Windows, Rust mungkin memerlukan Microsoft C++ Build Tools untuk kebutuhan kompilasi tertentu.

## 5. Memeriksa Hasil Instalasi

Setelah proses instalasi selesai, periksa apakah compiler dan Cargo sudah tersedia.

Periksa versi compiler:

```bash
rustc --version
```

Periksa versi Cargo:

```bash
cargo --version
```

Untuk memeriksa informasi toolchain secara lebih lengkap:

```bash
rustup show
```

Jika perintah tersebut berhasil dijalankan dan menampilkan informasi versi, instalasi dasar Rust sudah berhasil.

## 6. Membuat Program Rust Pertama

Sekarang kita akan mencoba membuat program sederhana tanpa Cargo terlebih dahulu.

### 6.1 Membuat Direktori Project

Buat direktori baru:

```bash
mkdir hello-rust
```

Masuk ke direktori tersebut:

```bash
cd hello-rust
```

### 6.2 Membuat File Rust

Buat file bernama `main.rs`.

Kemudian masukkan kode berikut:

```rust
fn main() {
    println!("Hello, Rust!");
}
```

Penjelasan kode:

- `fn` digunakan untuk mendefinisikan sebuah fungsi.
- `main()` merupakan fungsi utama yang menjadi titik awal eksekusi program.
- `println!()` merupakan macro untuk menampilkan teks ke terminal.

### 6.3 Melakukan Kompilasi

Jalankan perintah berikut:

```bash
rustc main.rs
```

Jika proses kompilasi berhasil, compiler akan menghasilkan executable dengan nama `main` atau `main.exe` pada Windows.

### 6.4 Menjalankan Program

Untuk Linux dan macOS:

```bash
./main
```

Untuk Windows:

```powershell
.\main.exe
```

Output yang diharapkan:

```text
Hello, Rust!
```

## 7. Menggunakan Cargo

Selain melakukan kompilasi secara langsung menggunakan `rustc`, kita dapat menggunakan Cargo untuk mengelola project.

Cargo akan membantu membuat struktur project, mengatur dependency, melakukan kompilasi, dan menjalankan program.

### 7.1 Membuat Project

Jalankan perintah:

```bash
cargo new hello-cargo
```

Perintah tersebut akan membuat project baru dengan struktur kurang lebih seperti berikut:

```text
hello-cargo/
├── Cargo.toml
├── .gitignore
└── src/
    └── main.rs
```

Keterangan:

| File / Direktori | Kegunaan                                       |
| ---------------- | ---------------------------------------------- |
| `Cargo.toml`     | Konfigurasi project dan dependency             |
| `.gitignore`     | Daftar file yang tidak perlu dimasukkan ke Git |
| `src/`           | Tempat menyimpan source code                   |
| `main.rs`        | File utama program                             |

### 7.2 Masuk ke Direktori Project

```bash
cd hello-cargo
```

### 7.3 Menjalankan Program

Jalankan:

```bash
cargo run
```

Cargo akan melakukan kompilasi apabila diperlukan, kemudian menjalankan program.

Output yang diharapkan:

```text
Hello, world!
```

### 7.4 Perintah Cargo Lainnya

Berikut beberapa perintah yang akan sering digunakan:

| Perintah                 | Kegunaan                                     |
| ------------------------ | -------------------------------------------- |
| `cargo new nama-project` | Membuat project baru                         |
| `cargo build`            | Melakukan kompilasi project                  |
| `cargo run`              | Mengompilasi dan menjalankan project         |
| `cargo check`            | Memeriksa kode tanpa menghasilkan executable |
| `cargo test`             | Menjalankan pengujian                        |
| `cargo clean`            | Menghapus hasil kompilasi                    |

## 8. Perbedaan `rustc` dan Cargo

| Aspek                 | `rustc`                 | Cargo                            |
| --------------------- | ----------------------- | -------------------------------- |
| Fungsi                | Compiler                | Project manager dan build system |
| Kompilasi             | Ya                      | Ya                               |
| Dependency management | Tidak dikelola langsung | Ya                               |
| Membuat project       | Manual                  | Otomatis                         |
| Menjalankan aplikasi  | Manual                  | Menggunakan `cargo run`          |

Untuk project yang akan dikembangkan lebih lanjut, penggunaan Cargo lebih disarankan karena pengelolaan project menjadi lebih terstruktur.

## 9. Latihan Mandiri

Coba kerjakan beberapa latihan berikut untuk memastikan pemahaman materi:

1. Instal Rust menggunakan `rustup`.
2. Periksa versi `rustc`.
3. Periksa versi Cargo.
4. Buat program menggunakan `rustc` tanpa Cargo.
5. Buat project baru menggunakan Cargo.
6. Ubah teks output menjadi nama sendiri.
7. Jalankan program menggunakan `cargo run`.
8. Coba jalankan `cargo check`.

## 10. Kesimpulan

Pada materi pertama ini, kita telah mengenal Rust, memahami karakteristik utamanya, mempelajari tools yang tersedia, dan mencoba membuat program sederhana.

Hal penting yang perlu diingat:

- Rust merupakan bahasa pemrograman yang mengutamakan performa dan keamanan memori.
- `rustup` digunakan untuk mengelola instalasi Rust.
- `rustc` merupakan compiler Rust.
- Cargo digunakan untuk mengelola project dan proses build.
- File dengan ekstensi `.rs` merupakan source code Rust.

## Materi Selanjutnya

Pada materi berikutnya, kita akan mempelajari **Tipe Data (Data Types)** di Rust, termasuk tipe data integer, floating-point, boolean, dan character.

Referensi tambahan:

- [Dokumentasi Resmi Rust](https://www.rust-lang.org/learn)
- [The Rust Programming Language Book](https://doc.rust-lang.org/book/)
- [Dokumentasi Cargo](https://doc.rust-lang.org/cargo/)
- [Rust Playground](https://play.rust-lang.org/)
