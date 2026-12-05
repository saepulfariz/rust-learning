# Belajar Rust Dasar #5: Control Flow

## Daftar Isi

- [Pengenalan Control Flow](#pengenalan-control-flow)
- [If / Else](#if--else)
- [Loop](#loop)
- [While](#while)
- [For](#for)
  - [Menggunakan Range](#menggunakan-range)
  - [Menggunakan Array](#menggunakan-array)
- [Match](#match)
- [Kesimpulan](#kesimpulan)

## Pengenalan Control Flow

Control flow merupakan mekanisme untuk mengatur bagaimana sebuah program menjalankan instruksi. Dengan control flow, program dapat mengambil keputusan berdasarkan kondisi tertentu maupun menjalankan kode secara berulang.

Tanpa control flow, program hanya akan mengeksekusi instruksi secara berurutan dari atas ke bawah.

Dalam Rust, terdapat beberapa mekanisme utama untuk mengatur alur program:

- **Percabangan (`if`/`else`)**: Menjalankan kode berdasarkan kondisi.
- **Perulangan (`loop`, `while`, dan `for`)**: Menjalankan kode berulang kali.
- **Pattern Matching (`match`)**: Memilih tindakan berdasarkan pola atau nilai tertentu.

Mari pelajari masing-masing mekanisme tersebut.

## If / Else

`if` digunakan untuk menjalankan blok kode ketika suatu kondisi bernilai `true`.

Rust mengharuskan kondisi pada `if` berupa nilai boolean (`true` atau `false`). Berbeda dengan beberapa bahasa lain, angka tidak dapat langsung digunakan sebagai kondisi.

Contoh:

```rust
fn main() {
    let number = 7;

    if number < 5 {
        println!("Angka kurang dari 5");
    } else if number == 5 {
        println!("Angka sama dengan 5");
    } else {
        println!("Angka lebih dari 5");
    }
}
```

Selain sebagai percabangan, `if` juga dapat digunakan sebagai **expression** untuk menghasilkan sebuah nilai.

Contoh:

```rust
fn main() {
    let age = 20;

    let status = if age >= 18 {
        "Dewasa"
    } else {
        "Anak-anak"
    };

    println!("Status: {}", status);
}
```

Perlu diperhatikan bahwa setiap cabang harus menghasilkan tipe data yang sama apabila hasilnya digunakan untuk mengisi sebuah variabel.

## Loop

`loop` digunakan untuk membuat perulangan tanpa batas. Perulangan akan terus berjalan sampai dihentikan menggunakan keyword `break`.

Contoh:

```rust
fn main() {
    let mut count = 0;

    loop {
        count += 1;

        println!("Hitungan: {}", count);

        if count == 5 {
            break;
        }
    }
}
```

Pada contoh tersebut, program akan melakukan perulangan dan menampilkan angka mulai dari `1` sampai `5`.

Selain `break`, Rust juga menyediakan `continue` untuk melewati sisa instruksi pada iterasi saat ini dan langsung melanjutkan ke iterasi berikutnya.

Contoh:

```rust
fn main() {
    let mut number = 0;

    loop {
        number += 1;

        if number == 3 {
            continue;
        }

        println!("Angka: {}", number);

        if number == 5 {
            break;
        }
    }
}
```

## While

`while` digunakan untuk melakukan perulangan selama kondisi tertentu masih bernilai `true`.

Berbeda dengan `loop`, perulangan `while` akan berhenti secara otomatis ketika kondisinya bernilai `false`.

Contoh:

```rust
fn main() {
    let mut number = 3;

    while number > 0 {
        println!("Countdown: {}", number);

        number -= 1;
    }

    println!("Go!");
}
```

Pada contoh tersebut, perulangan berjalan selama nilai `number` lebih besar dari nol.

Setiap iterasi mengurangi nilai `number` sebanyak satu hingga kondisi tidak lagi terpenuhi.

## For

`for` merupakan salah satu bentuk perulangan yang paling umum digunakan di Rust.

Biasanya, `for` digunakan untuk melakukan iterasi terhadap range maupun koleksi seperti array dan vector.

### Menggunakan Range

Contoh:

```rust
fn main() {
    for i in 1..5 {
        println!("i: {}", i);
    }
}
```

Range `1..5` menghasilkan angka mulai dari `1` sampai `4`. Angka terakhir tidak disertakan.

Jika ingin menyertakan angka terakhir, gunakan operator `..=`.

Contoh:

```rust
fn main() {
    for i in 1..=5 {
        println!("i: {}", i);
    }
}
```

### Menggunakan Array

Perulangan `for` juga dapat digunakan untuk membaca setiap elemen array.

Contoh:

```rust
fn main() {
    let arr = [10, 20, 30];

    for value in arr {
        println!("Nilai array: {}", value);
    }
}
```

Program akan mengakses setiap elemen array dan menampilkan nilainya secara berurutan.

## Match

`match` merupakan salah satu fitur penting dalam Rust yang digunakan untuk mencocokkan sebuah nilai dengan beberapa pola.

Konsepnya mirip dengan `switch` pada bahasa pemrograman lain, tetapi `match` memiliki kemampuan **pattern matching** yang lebih fleksibel.

Contoh:

```rust
fn main() {
    let number = 2;

    match number {
        1 => println!("Satu"),
        2 | 3 => println!("Dua atau Tiga"),
        4..=10 => println!("Antara 4 sampai 10"),
        _ => println!("Selain itu"),
    }
}
```

Penjelasan pola pada contoh tersebut:

- `1`: Cocok jika nilainya adalah `1`.
- `2 | 3`: Cocok jika nilainya `2` atau `3`.
- `4..=10`: Cocok jika nilainya berada dalam rentang `4` sampai `10`, termasuk kedua batasnya.
- `_`: Menangani semua kemungkinan nilai lainnya.

Salah satu keunggulan `match` adalah Rust memastikan seluruh kemungkinan pola sudah ditangani. Hal ini membantu mengurangi kesalahan ketika program dijalankan.

## Kesimpulan

Control flow merupakan bagian fundamental dalam pemrograman Rust karena memungkinkan program mengambil keputusan dan menjalankan instruksi secara berulang.

Pada pembahasan ini, kita telah mempelajari beberapa mekanisme control flow:

| Keyword | Fungsi |
| --- | --- |
| `if`/`else` | Membuat percabangan berdasarkan kondisi |
| `loop` | Membuat perulangan tanpa batas |
| `while` | Mengulang kode selama kondisi bernilai `true` |
| `for` | Melakukan iterasi terhadap range atau koleksi |
| `match` | Mencocokkan nilai berdasarkan pola |

Dengan memahami konsep tersebut, kita sudah memiliki dasar untuk membuat alur program yang lebih dinamis dan terstruktur menggunakan Rust.

Materi selanjutnya adalah **Function** di Rust, yang membahas cara membuat fungsi, menggunakan parameter, dan mengembalikan nilai.

Selamat belajar Rust!
