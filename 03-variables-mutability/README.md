# Belajar Rust Dasar #3: Variable & Mutability

## Daftar Isi

- [Apa Itu Variable?](#apa-itu-variable)
- [Immutable Variable](#immutable-variable)
- [Mutable Variable](#mutable-variable)
- [Constant](#constant)
- [Shadowing](#shadowing)
  - [Perbedaan Shadowing dan Mutability](#perbedaan-shadowing-dan-mutability)
- [Kesimpulan](#kesimpulan)

## Apa Itu Variable?

Variabel merupakan tempat untuk menyimpan data yang nantinya dapat digunakan selama program berjalan.

Dalam bahasa Rust, variabel dibuat menggunakan keyword `let`.

Contoh:

```rust
fn main() {
    let name = "Rust";

    println!("Hello, {}", name);
}
```

Pada contoh tersebut, kita membuat variabel bernama `name` yang menyimpan teks `"Rust"`.

Salah satu karakteristik Rust adalah variabel secara default bersifat **immutable**, artinya nilainya tidak dapat diubah setelah dideklarasikan.

## Immutable Variable

**Immutable** adalah kondisi ketika sebuah variabel tidak diperbolehkan mengalami perubahan nilai setelah proses inisialisasi.

Perhatikan contoh berikut:

```rust
fn main() {
    let x = 10;

    x = 20; // Error: variabel immutable tidak dapat diubah
}
```

Kode tersebut akan menghasilkan error ketika proses kompilasi karena variabel `x` tidak dideklarasikan sebagai variabel yang dapat diubah.

Penggunaan immutable membantu menjaga konsistensi data dan mengurangi kemungkinan perubahan nilai yang tidak disengaja.

## Mutable Variable

Apabila sebuah variabel perlu diperbarui nilainya, Rust menyediakan keyword `mut`.

Dengan menambahkan `mut` setelah `let`, variabel tersebut dapat mengalami perubahan nilai.

Contoh:

```rust
fn main() {
    let mut counter = 0;

    counter = counter + 1;

    println!("Counter: {}", counter);
}
```

Output:

```text
Counter: 1
```

Pada contoh di atas, variabel `counter` awalnya memiliki nilai `0`, kemudian nilainya diperbarui menjadi `1`.

Jadi, gunakan `mut` ketika sebuah variabel memang perlu dimodifikasi selama program berjalan.

## Constant

Selain menggunakan `let`, Rust menyediakan keyword `const` untuk membuat konstanta.

Konstanta merupakan nilai yang ditetapkan sejak awal dan tidak dapat diubah selama program berjalan.

Contoh:

```rust
const MAX_POINTS: u32 = 100_000;

fn main() {
    println!("Max: {}", MAX_POINTS);
}
```

Beberapa karakteristik konstanta di Rust:

- Harus menggunakan deklarasi tipe data secara eksplisit.
- Nilainya harus dapat ditentukan pada saat kompilasi.
- Tidak dapat menggunakan `mut`.
- Dapat dideklarasikan di luar fungsi.
- Penamaan konstanta umumnya menggunakan huruf kapital dengan pemisah underscore (`SCREAMING_SNAKE_CASE`).

Perbedaan utama antara `let` dan `const` adalah cara deklarasi serta waktu penentuan nilainya.

## Shadowing

Rust memiliki fitur bernama **shadowing** yang memungkinkan kita mendeklarasikan variabel baru menggunakan nama yang sama dengan variabel sebelumnya.

Deklarasi terbaru akan menggantikan akses terhadap deklarasi sebelumnya dalam cakupan yang sama.

Contoh:

```rust
fn main() {
    let x = 5;

    let x = x + 1;

    let x = x * 2;

    println!("Nilai x: {}", x);
}
```

Output:

```text
Nilai x: 12
```

Proses perhitungannya:

1. Variabel `x` pertama memiliki nilai `5`.
2. Deklarasi berikutnya membuat `x` baru dengan nilai `6`.
3. Deklarasi terakhir membuat `x` baru dengan nilai `12`.

### Perbedaan Shadowing dan Mutability

Meskipun keduanya memungkinkan perubahan nilai yang digunakan dalam program, terdapat perbedaan mendasar:

**Mutability (`mut`):**

- Mengubah nilai pada variabel yang sama.
- Tipe data variabel tetap harus sesuai dengan tipe awalnya.

**Shadowing:**

- Membuat deklarasi variabel baru menggunakan nama yang sama.
- Dapat digunakan untuk mengubah tipe data variabel.
- Deklarasi sebelumnya tetap ada, tetapi tertutupi dalam cakupan yang berlaku.

Contoh shadowing dengan perubahan tipe data:

```rust
fn main() {
    let value = "Rust";

    let value = value.len();

    println!("Panjang teks: {}", value);
}
```

Output:

```text
Panjang teks: 4
```

Pada contoh tersebut, `value` awalnya menyimpan string, kemudian dideklarasikan ulang untuk menyimpan hasil perhitungan panjang string yang bertipe integer.

## Kesimpulan

Dalam Rust, pengelolaan variabel memiliki beberapa konsep penting yang perlu dipahami:

- **Variable**: Digunakan untuk menyimpan data dan dideklarasikan menggunakan `let`.
- **Immutable**: Menjadi sifat bawaan variabel sehingga nilainya tidak dapat diubah.
- **Mutable**: Menggunakan keyword `mut` agar nilai variabel dapat diperbarui.
- **Constant**: Menggunakan `const` untuk menyimpan nilai tetap yang ditentukan saat kompilasi.
- **Shadowing**: Memungkinkan deklarasi variabel baru dengan nama yang sama, bahkan dengan tipe data berbeda.

Memahami konsep-konsep tersebut merupakan langkah penting sebelum mempelajari materi Rust yang lebih lanjut.

Pada pembahasan berikutnya, kita akan mempelajari **Operator** dalam Rust.
