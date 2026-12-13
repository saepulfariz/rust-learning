# Belajar Rust Dasar #17: Collection

## Daftar Isi

- [Mengenal Collection](#mengenal-collection)
- [1. Vector](#1-vector)
  - [Membuat Vector](#membuat-vector)
  - [Membuat Vector dengan Macro `vec!`](#membuat-vector-dengan-macro-vec)
  - [Mengakses Elemen Vector](#mengakses-elemen-vector)
  - [Melakukan Iterasi pada Vector](#melakukan-iterasi-pada-vector)
- [2. HashMap](#2-hashmap)
  - [Membuat HashMap](#membuat-hashmap)
  - [Mengambil Value Berdasarkan Key](#mengambil-value-berdasarkan-key)
  - [Mengubah Value](#mengubah-value)
  - [Melakukan Iterasi pada HashMap](#melakukan-iterasi-pada-hashmap)
- [3. HashSet](#3-hashset)
  - [Membuat HashSet](#membuat-hashset)
  - [Menghindari Data Duplikat](#menghindari-data-duplikat)
  - [Memeriksa Keberadaan Data](#memeriksa-keberadaan-data)
  - [Menghapus Elemen](#menghapus-elemen)
- [Perbandingan Collection](#perbandingan-collection)
- [Kesimpulan](#kesimpulan)

## Mengenal Collection

Dalam pemrograman, sering kali kita perlu menyimpan dan mengelola sekumpulan data sekaligus. Misalnya, daftar nama pengguna, kumpulan nilai siswa, atau data produk dalam sebuah aplikasi.

Rust menyediakan fitur bernama **Collection** untuk memenuhi kebutuhan tersebut.

Collection merupakan struktur data yang dapat menyimpan banyak elemen dalam satu variabel. Berbeda dengan array biasa yang memiliki ukuran tetap, beberapa collection di Rust dapat bertambah atau berkurang sesuai kebutuhan selama program berjalan.

Rust menyediakan berbagai jenis collection melalui standard library. Tiga jenis yang sering digunakan adalah:

- **Vector (`Vec<T>`)**: Menyimpan kumpulan elemen secara berurutan.
- **HashMap (`HashMap<K, V>`)**: Menyimpan data menggunakan pasangan key dan value.
- **HashSet (`HashSet<T>`)**: Menyimpan sekumpulan nilai tanpa duplikasi.

Berikut pembahasan masing-masing collection beserta contoh penerapannya.

## 1. Vector

`Vector` merupakan collection yang digunakan untuk menyimpan sejumlah elemen dengan tipe data yang sama.

Salah satu keunggulan Vector adalah ukurannya dapat berubah secara dinamis. Kita bisa menambahkan maupun menghapus elemen ketika program sedang berjalan.

### Membuat Vector

Untuk membuat Vector kosong, kita dapat menggunakan `Vec::new()`.

Contoh:

```rust
fn main() {
    let mut angka: Vec<i32> = Vec::new();

    angka.push(10);
    angka.push(20);
    angka.push(30);

    println!("Data angka: {:?}", angka);
}
```

Penjelasan:

- `Vec<i32>` menunjukkan bahwa Vector menampung bilangan bulat bertipe `i32`.
- `Vec::new()` digunakan untuk membuat Vector kosong.
- `mut` diperlukan karena isi Vector akan diubah.
- `push()` digunakan untuk menambahkan elemen ke bagian akhir Vector.

Output:

```text
Data angka: [10, 20, 30]
```

### Membuat Vector dengan Macro `vec!`

Selain menggunakan `Vec::new()`, kita juga bisa menginisialisasi Vector secara langsung menggunakan macro `vec!`.

```rust
fn main() {
    let angka = vec![1, 2, 3, 4, 5];

    println!("{:?}", angka);
}
```

Cara ini lebih praktis ketika kita sudah mengetahui elemen yang ingin dimasukkan sejak awal.

### Mengakses Elemen Vector

Setiap elemen Vector memiliki indeks yang dimulai dari angka `0`.

Contoh:

```rust
fn main() {
    let angka = vec![10, 20, 30, 40];

    println!("Elemen pertama: {}", angka[0]);
    println!("Elemen kedua: {}", angka[1]);
}
```

Kita juga dapat menggunakan method `get()` untuk mengakses elemen dengan penanganan indeks yang lebih aman.

```rust
fn main() {
    let angka = vec![10, 20, 30];

    match angka.get(5) {
        Some(nilai) => println!("Nilai: {}", nilai),
        None => println!("Indeks tidak ditemukan"),
    }
}
```

Perbedaan pentingnya:

- Menggunakan `angka[index]` akan menyebabkan panic jika indeks tidak tersedia.
- Menggunakan `get(index)` akan menghasilkan `Option`, sehingga kondisi indeks yang tidak tersedia dapat ditangani.

### Melakukan Iterasi pada Vector

Untuk membaca seluruh elemen Vector, kita bisa menggunakan perulangan `for`.

```rust
fn main() {
    let angka = vec![10, 20, 30];

    for nilai in &angka {
        println!("Nilai: {}", nilai);
    }
}
```

Penggunaan `&angka` memungkinkan kita membaca elemen tanpa memindahkan kepemilikan Vector.

## 2. HashMap

`HashMap` merupakan collection yang menyimpan data dalam bentuk pasangan *key-value*.

Setiap key digunakan sebagai identitas untuk mengakses value yang berkaitan dengannya.

Contohnya, kita ingin menyimpan nama siswa beserta nilai yang diperoleh.

### Membuat HashMap

`HashMap` dapat digunakan dengan mengimpor modul dari `std::collections`.

Contoh:

```rust
use std::collections::HashMap;

fn main() {
    let mut nilai = HashMap::new();

    nilai.insert(String::from("Andi"), 90);
    nilai.insert(String::from("Budi"), 85);
    nilai.insert(String::from("Citra"), 95);

    println!("{:?}", nilai);
}
```

Penjelasan:

- `HashMap::new()` membuat HashMap kosong.
- `insert()` digunakan untuk menambahkan pasangan key-value.
- `String::from()` membuat nilai bertipe `String`.
- Setiap nama digunakan sebagai key, sedangkan angka merupakan value.

### Mengambil Value Berdasarkan Key

Untuk mendapatkan value dari suatu key, kita dapat menggunakan method `get()`.

```rust
use std::collections::HashMap;

fn main() {
    let mut nilai = HashMap::new();

    nilai.insert("Andi", 90);
    nilai.insert("Budi", 85);

    if let Some(skor) = nilai.get("Andi") {
        println!("Nilai Andi: {}", skor);
    }
}
```

Method `get()` mengembalikan `Option`, sehingga kita dapat menggunakan `if let` untuk memeriksa apakah key tersedia.

### Mengubah Value

Jika key yang dimasukkan sudah tersedia, penggunaan `insert()` akan mengganti value sebelumnya.

```rust
use std::collections::HashMap;

fn main() {
    let mut nilai = HashMap::new();

    nilai.insert("Andi", 80);

    nilai.insert("Andi", 95);

    println!("{:?}", nilai);
}
```

Dalam contoh tersebut, nilai Andi yang sebelumnya `80` berubah menjadi `95`.

### Melakukan Iterasi pada HashMap

Kita dapat menggunakan perulangan untuk membaca seluruh pasangan key-value.

```rust
use std::collections::HashMap;

fn main() {
    let mut nilai = HashMap::new();

    nilai.insert("Andi", 90);
    nilai.insert("Budi", 85);
    nilai.insert("Citra", 95);

    for (nama, skor) in &nilai {
        println!("{} memperoleh nilai {}", nama, skor);
    }
}
```

> **Catatan:** Urutan iterasi `HashMap` tidak dijamin mengikuti urutan ketika data dimasukkan.

## 3. HashSet

`HashSet` merupakan collection yang digunakan untuk menyimpan sekumpulan nilai unik.

Artinya, sebuah nilai tidak akan disimpan lebih dari satu kali. Jika kita memasukkan elemen yang sudah ada, `HashSet` tidak akan menambahkan duplikat tersebut.

`HashSet` cocok digunakan untuk kebutuhan seperti:

- Menyimpan daftar username unik.
- Menghindari data ganda.
- Memeriksa keberadaan suatu elemen.
- Melakukan operasi himpunan.

### Membuat HashSet

Untuk menggunakan `HashSet`, kita perlu mengimpor modul dari `std::collections`.

```rust
use std::collections::HashSet;

fn main() {
    let mut buah = HashSet::new();

    buah.insert("Apel");
    buah.insert("Jeruk");
    buah.insert("Mangga");

    println!("{:?}", buah);
}
```

Method `insert()` digunakan untuk memasukkan elemen ke dalam `HashSet`.

### Menghindari Data Duplikat

Salah satu karakteristik utama `HashSet` adalah tidak menyimpan nilai yang sama lebih dari satu kali.

Contoh:

```rust
use std::collections::HashSet;

fn main() {
    let mut buah = HashSet::new();

    buah.insert("Apel");
    buah.insert("Jeruk");
    buah.insert("Apel");

    println!("Jumlah data: {}", buah.len());
    println!("{:?}", buah);
}
```

Meskipun `"Apel"` dimasukkan sebanyak dua kali, jumlah elemen yang tersimpan tetap dua.

### Memeriksa Keberadaan Data

Untuk memeriksa apakah suatu elemen terdapat dalam `HashSet`, kita bisa menggunakan method `contains()`.

```rust
use std::collections::HashSet;

fn main() {
    let mut buah = HashSet::new();

    buah.insert("Apel");
    buah.insert("Jeruk");

    if buah.contains("Jeruk") {
        println!("Jeruk tersedia");
    } else {
        println!("Jeruk tidak tersedia");
    }
}
```

Method `contains()` menghasilkan nilai boolean:

- `true` jika elemen ditemukan.
- `false` jika elemen tidak ditemukan.

### Menghapus Elemen

Kita juga dapat menghapus elemen menggunakan method `remove()`.

```rust
use std::collections::HashSet;

fn main() {
    let mut buah = HashSet::new();

    buah.insert("Apel");
    buah.insert("Jeruk");
    buah.insert("Mangga");

    buah.remove("Jeruk");

    println!("{:?}", buah);
}
```

Setelah method `remove()` dijalankan, elemen `"Jeruk"` tidak lagi menjadi bagian dari `HashSet`.

## Perbandingan Collection

Berikut perbedaan utama dari ketiga collection yang sudah dipelajari:

| Collection | Fungsi | Duplikasi | Akses Data |
| --- | --- | --- | --- |
| `Vector` | Menyimpan data berurutan | Diperbolehkan | Berdasarkan indeks |
| `HashMap` | Menyimpan pasangan key-value | Key harus unik | Berdasarkan key |
| `HashSet` | Menyimpan kumpulan nilai unik | Tidak diperbolehkan | Berdasarkan keberadaan nilai |

Pemilihan collection sebaiknya disesuaikan dengan kebutuhan aplikasi:

- Gunakan **Vector** ketika membutuhkan daftar data yang memiliki urutan.
- Gunakan **HashMap** ketika membutuhkan hubungan antara sebuah key dan value.
- Gunakan **HashSet** ketika membutuhkan kumpulan data unik tanpa duplikasi.

## Kesimpulan

Collection merupakan bagian penting dalam Rust karena membantu kita mengelola sekumpulan data secara lebih fleksibel.

Dalam pembahasan ini, kita telah mengenal tiga collection utama:

- **Vector (`Vec<T>`)** untuk menyimpan elemen secara berurutan dan mendukung perubahan ukuran.
- **HashMap (`HashMap<K, V>`)** untuk mengelola data menggunakan pasangan key-value.
- **HashSet (`HashSet<T>`)** untuk menyimpan elemen unik tanpa duplikasi.

Ketiganya memiliki karakteristik dan kegunaan masing-masing. Dengan memahami perbedaannya, kita dapat menentukan struktur data yang tepat sesuai kebutuhan program.

Selanjutnya, kita bisa mempelajari **Iterator** di Rust, sebuah fitur yang memudahkan pengolahan elemen-elemen pada collection secara efisien dan ekspresif.
