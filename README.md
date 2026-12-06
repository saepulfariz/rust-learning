# Rust Learning 🦀

Repositori ini berisi catatan pembelajaran dan kumpulan contoh kode bahasa pemrograman **Rust** dari konsep dasar hingga topik lanjutan. Materi disusun bertahap dan akan terus diperbarui secara berkala.

## Prasyarat

Sebelum menjalankan contoh kode di repositori ini, pastikan toolchain Rust sudah terpasang:

- `rustup` (toolchain manager)
- `rustc` (compiler Rust)
- `cargo` (package manager & build system)

Jika belum terpasang, ikuti panduan pada materi [01 - Introduction & Installation](./01-introduction-installation/README.md).

## Daftar Materi

| No  | Materi                                                                  | Topik Utama                                                                | Status          |
| --- | ----------------------------------------------------------------------- | -------------------------------------------------------------------------- | --------------- |
| 01  | [Introduction & Installation](./01-introduction-installation/README.md) | Pengenalan Rust, instalasi `rustup`, `rustc`, dan Cargo                    | ✅ Selesai      |
| 02  | [Data Types](./02-data-types/README.md)                                 | Scalar types, compound types, type inference, dan type casting             | ✅ Selesai      |
| 03  | [Variables & Mutability](./03-variables-mutability/README.md)           | `let`, `mut`, `const`, dan shadowing                                       | ✅ Selesai      |
| 04  | [Operators](./04-operators/README.md)                                   | Aritmatika, perbandingan, logika, penugasan, bitwise, dan range            | ✅ Selesai      |
| 05  | [Control Flow](./05-control-flow/README.md)                             | `if`/`else`, `loop`, `while`, `for`, dan `match`                           | ✅ Selesai      |
| 06  | [Functions](./06-functions/README.md)                                   | Fungsi, parameter, return value, `return`, dan `Option<T>`                 | ✅ Selesai      |
| 07  | [Ownership](./07-ownership/README.md)                                   | Aturan ownership, move, trait `Copy`, dan fungsi                           | ✅ Selesai      |
| 08  | [Borrowing & References](./08-borrowing-references/README.md)           | Reference (`&`), mutable reference (`&mut`), dan aturan borrowing          | ✅ Selesai      |
| 09  | [Slices & Strings](./09-slices-strings/README.md)                       | `&str`, `String`, dan slice pada array                                     | ✅ Selesai      |
| 10  | [Structs](./10-structs/README.md)                                       | Struct, mutable struct, shorthand, update syntax, tuple & unit-like struct | ✅ Selesai      |
| 11  | Enums & Pattern Matching                                                | Definisi `enum` dan pencocokan pola lanjutan                               | 🚧 Segera Hadir |
| 12  | Option & Result                                                         | Penanganan nilai opsional dan hasil operasi                                | 🚧 Segera Hadir |
| 13  | Generics                                                                | Tipe generik pada fungsi, struct, dan enum                                 | 🚧 Segera Hadir |
| 14  | Traits                                                                  | Shared behavior dan trait bounds                                           | 🚧 Segera Hadir |
| 15  | Modules & Packages                                                      | Pengorganisasian kode dengan `mod`, crate, dan package                     | 🚧 Segera Hadir |
| 16  | Error Handling                                                          | `panic!`, `Result`, dan operator `?`                                       | 🚧 Segera Hadir |
| 17  | Collections                                                             | `Vec<T>`, `HashMap`, dan koleksi standar lainnya                           | 🚧 Segera Hadir |
| 18  | Iterators                                                               | Konsep iterator dan method adapter                                         | 🚧 Segera Hadir |
| 19  | Closures                                                                | Anonymous function dan capture environment                                 | 🚧 Segera Hadir |
| 20  | Concurrency                                                             | Thread, message passing, dan shared state                                  | 🚧 Segera Hadir |

> **Catatan:** Materi `11` sampai `20` masih dalam rencana dan akan ditambahkan secara berkala.

## Struktur Direktori

```text
rust-learning/
├── 01-introduction-installation/
├── 02-data-types/
├── 03-variables-mutability/
├── 04-operators/
├── 05-control-flow/
├── 06-functions/
├── 07-ownership/
├── 08-borrowing-references/
├── 09-slices-strings/
├── 10-structs/
├── 11-enums-pattern-matching/    (rencana)
├── 12-option-result/             (rencana)
├── 13-generics/                  (rencana)
├── 14-traits/                    (rencana)
├── 15-modules-packages/          (rencana)
├── 16-error-handling/            (rencana)
├── 17-collections/               (rencana)
├── 18-iterators/                 (rencana)
├── 19-closures/                  (rencana)
└── 20-concurrency/               (rencana)
```

## Cara Menjalankan Contoh

Setiap materi dilengkapi dengan project Cargo yang memiliki `src/main.rs` (demo gabungan) dan folder `examples/` (contoh terpisah per subtopik).

### Menjalankan demo utama

Masuk ke folder project Cargo pada materi yang diinginkan, lalu jalankan:

```bash
cd 02-data-types/data_types
cargo run
```

### Menjalankan example tertentu

Untuk menjalankan satu topik spesifik dari folder `examples/`:

```bash
cargo run --example integer
```

> Untuk daftar example yang tersedia pada setiap materi, lihat isi folder `examples/` di masing-masing project.

### Menjalankan program tanpa Cargo (Bab 01)

Khusus contoh `hello_rust` pada bab 01:

```bash
cd 01-introduction-installation/hello_rust
rustc main.rs
./main        # Linux/macOS
.\main.exe    # Windows
```

## Referensi

- [Dokumentasi Resmi Rust](https://www.rust-lang.org/learn)
- [The Rust Programming Language Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rust Playground](https://play.rust-lang.org/)
