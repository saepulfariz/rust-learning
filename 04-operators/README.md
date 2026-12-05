# Belajar Rust Dasar #4: Operator

## Daftar Isi

- [Pengenalan Operator](#pengenalan-operator)
- [Operator Aritmatika](#operator-aritmatika)
- [Operator Perbandingan](#operator-perbandingan)
- [Operator Logika](#operator-logika)
- [Operator Penugasan](#operator-penugasan)
- [Operator Bitwise](#operator-bitwise)
- [Operator Range](#operator-range)
- [Kesimpulan](#kesimpulan)

## Pengenalan Operator

Operator merupakan simbol yang digunakan untuk melakukan operasi terhadap suatu nilai atau variabel. Dalam pemrograman Rust, operator dapat digunakan untuk melakukan perhitungan matematika, membandingkan nilai, menjalankan operasi logika, memanipulasi bit, hingga menentukan rentang angka.

Rust menyediakan berbagai jenis operator yang dapat membantu kita membangun ekspresi dan logika program.

Berikut beberapa kelompok operator yang perlu dipahami:

## Operator Aritmatika

Operator aritmatika digunakan untuk melakukan operasi perhitungan matematika.

| Operator | Contoh | Keterangan |
| --- | --- | --- |
| `+` | `a + b` | Penjumlahan |
| `-` | `a - b` | Pengurangan |
| `*` | `a * b` | Perkalian |
| `/` | `a / b` | Pembagian |
| `%` | `a % b` | Sisa hasil pembagian |

Contoh penggunaan:

```rust
fn main() {
    let a = 10;
    let b = 3;

    println!("Penjumlahan: {}", a + b);
    println!("Pengurangan: {}", a - b);
    println!("Perkalian: {}", a * b);
    println!("Pembagian: {}", a / b);
    println!("Modulo: {}", a % b);
}
```

Pada contoh tersebut, Rust menjalankan beberapa operasi matematika menggunakan dua variabel, yaitu `a` dan `b`.

Perlu diperhatikan bahwa pembagian dua bilangan integer akan menghasilkan nilai integer. Oleh karena itu, `10 / 3` menghasilkan `3`, bukan `3.333...`.

## Operator Perbandingan

Operator perbandingan digunakan untuk membandingkan dua nilai. Hasil dari operasi ini berupa nilai boolean, yaitu `true` atau `false`.

| Operator | Contoh | Keterangan |
| --- | --- | --- |
| `==` | `x == y` | Sama dengan |
| `!=` | `x != y` | Tidak sama dengan |
| `<` | `x < y` | Lebih kecil |
| `>` | `x > y` | Lebih besar |
| `<=` | `x <= y` | Lebih kecil atau sama dengan |
| `>=` | `x >= y` | Lebih besar atau sama dengan |

Contoh penggunaan:

```rust
fn main() {
    let x = 5;
    let y = 10;

    println!("x == y: {}", x == y);
    println!("x != y: {}", x != y);
    println!("x < y: {}", x < y);
    println!("x > y: {}", x > y);
    println!("x <= y: {}", x <= y);
    println!("x >= y: {}", x >= y);
}
```

Operator perbandingan sering digunakan dalam percabangan dan perulangan untuk menentukan apakah suatu kondisi terpenuhi.

## Operator Logika

Operator logika digunakan untuk menggabungkan atau membalikkan kondisi boolean.

Rust menyediakan tiga operator logika utama:

| Operator | Contoh | Keterangan |
| --- | --- | --- |
| `&&` | `a && b` | AND, bernilai `true` jika kedua kondisi `true` |
| `\|\|` | `a \|\| b` | OR, bernilai `true` jika salah satu kondisi `true` |
| `!` | `!a` | NOT, membalikkan nilai boolean |

Contoh penggunaan:

```rust
fn main() {
    let a = true;
    let b = false;

    println!("AND: {}", a && b);
    println!("OR: {}", a || b);
    println!("NOT: {}", !a);
}
```

Operator logika sangat berguna ketika program membutuhkan lebih dari satu kondisi untuk menentukan suatu keputusan.

Sebagai contoh, operator `&&` dapat digunakan ketika dua persyaratan harus terpenuhi secara bersamaan.

## Operator Penugasan

Operator penugasan digunakan untuk memberikan nilai atau memperbarui nilai yang dimiliki sebuah variabel.

Berikut beberapa operator penugasan yang tersedia:

| Operator | Contoh | Bentuk Operasi |
| --- | --- | --- |
| `=` | `x = 5` | Memberikan nilai `5` ke `x` |
| `+=` | `x += 3` | `x = x + 3` |
| `-=` | `x -= 2` | `x = x - 2` |
| `*=` | `x *= 2` | `x = x * 2` |
| `/=` | `x /= 2` | `x = x / 2` |
| `%=` | `x %= 2` | `x = x % 2` |

Contoh penggunaan:

```rust
fn main() {
    let mut x = 5;

    x += 3;
    x *= 2;

    println!("Nilai x: {}", x);
}
```

Variabel `x` menggunakan kata kunci `mut` karena nilainya akan diubah setelah deklarasi.

Urutan operasi pada contoh tersebut adalah:

1. Nilai awal `x` adalah `5`.
2. `x += 3` menghasilkan nilai `8`.
3. `x *= 2` menghasilkan nilai `16`.

Dengan demikian, hasil akhir yang ditampilkan adalah `16`.

## Operator Bitwise

Operator bitwise digunakan untuk melakukan operasi secara langsung terhadap representasi bit dari suatu bilangan integer.

Berikut operator bitwise yang umum digunakan:

| Operator | Contoh | Keterangan |
| --- | --- | --- |
| `&` | `a & b` | AND bit |
| `\|` | `a \| b` | OR bit |
| `^` | `a ^ b` | XOR bit |
| `<<` | `a << 1` | Menggeser bit ke kiri |
| `>>` | `b >> 1` | Menggeser bit ke kanan |

Contoh penggunaan:

```rust
fn main() {
    let a = 0b1010; // 10
    let b = 0b1100; // 12

    println!("AND: {:b}", a & b);
    println!("OR: {:b}", a | b);
    println!("XOR: {:b}", a ^ b);
    println!("Shift Left: {:b}", a << 1);
    println!("Shift Right: {:b}", b >> 2);
}
```

Prefix `0b` digunakan untuk menuliskan angka dalam format biner.

Sementara itu, format `{:b}` pada `println!` digunakan untuk menampilkan nilai dalam bentuk biner.

Operator bitwise biasanya digunakan dalam pengolahan data tingkat rendah, manipulasi flag, dan operasi yang berhubungan dengan representasi bit.

## Operator Range

Operator range digunakan untuk menentukan rentang nilai. Dalam Rust, operator ini sering dimanfaatkan ketika membuat perulangan menggunakan `for`.

Terdapat dua bentuk range yang umum digunakan:

| Operator | Contoh | Keterangan |
| --- | --- | --- |
| `..` | `1..5` | Rentang dari `1` sampai sebelum `5` |
| `..=` | `1..=5` | Rentang dari `1` sampai termasuk `5` |

Contoh penggunaan:

```rust
fn main() {
    // Range eksklusif
    for i in 1..5 {
        println!("Eksklusif: {}", i);
    }

    // Range inklusif
    for i in 1..=5 {
        println!("Inklusif: {}", i);
    }
}
```

Perbedaan kedua operator tersebut terletak pada batas akhirnya.

- `1..5` menghasilkan angka `1`, `2`, `3`, dan `4`.
- `1..=5` menghasilkan angka `1`, `2`, `3`, `4`, dan `5`.

## Kesimpulan

Operator merupakan salah satu konsep dasar yang penting dalam bahasa pemrograman Rust. Dengan memahami berbagai jenis operator, kita dapat melakukan perhitungan, membandingkan nilai, menggabungkan kondisi, memperbarui variabel, memanipulasi bit, dan menentukan rentang nilai.

Jenis operator yang telah dipelajari meliputi:

- **Aritmatika** untuk operasi matematika.
- **Perbandingan** untuk membandingkan dua nilai.
- **Logika** untuk mengolah kondisi boolean.
- **Penugasan** untuk memberikan atau memperbarui nilai variabel.
- **Bitwise** untuk melakukan operasi pada tingkat bit.
- **Range** untuk menentukan rentang nilai.

Memahami operator akan membantu kita ketika mulai mempelajari konsep pemrograman yang lebih kompleks.

Pada pembahasan berikutnya, kita akan mempelajari **Control Flow** di Rust, termasuk penggunaan `if`, `match`, dan `loop` untuk mengatur alur eksekusi program.
