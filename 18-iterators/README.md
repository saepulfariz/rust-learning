# Belajar Rust Dasar #18: Iterator

## Daftar Isi

- [Pengenalan Iterator](#pengenalan-iterator)
- [Membuat Iterator](#membuat-iterator)
- [Iterator Mutable](#iterator-mutable)
- [Mengonsumsi Iterator](#mengonsumsi-iterator)
- [Iterator dengan `next()`](#iterator-dengan-next)
- [Lazy Evaluation](#lazy-evaluation)
- [Kesimpulan](#kesimpulan)

## Pengenalan Iterator

Dalam Rust, collection seperti `Vec`, `HashMap`, dan `HashSet` digunakan untuk menyimpan kumpulan data.

Ketika bekerja dengan collection, kita sering perlu melakukan berbagai operasi, seperti:

- Mengakses elemen satu per satu.
- Mengubah nilai setiap elemen.
- Memfilter data berdasarkan kondisi.
- Menghitung jumlah seluruh elemen.
- Mengubah data menjadi collection baru.

Rust menyediakan fitur bernama **Iterator** untuk mempermudah proses tersebut.

Iterator merupakan mekanisme untuk mengakses elemen secara berurutan. Selain digunakan dalam perulangan, iterator juga mendukung pemrosesan data menggunakan berbagai method seperti `map()`, `filter()`, dan `collect()`.

Salah satu keunggulan iterator di Rust adalah mendukung konsep **Lazy Evaluation**, yaitu proses yang baru dijalankan ketika hasil iterator benar-benar dibutuhkan.

## Membuat Iterator

Untuk membuat iterator dari collection, kita dapat menggunakan method `iter()`.

Contoh:

```rust
fn main() {
    let angka = vec![10, 20, 30];

    for n in angka.iter() {
        println!("Angka: {}", n);
    }
}
```

Output:

```text
Angka: 10
Angka: 20
Angka: 30
```

Method `iter()` menghasilkan iterator yang mengakses elemen menggunakan reference.

Dengan demikian, elemen asli dalam collection tidak dipindahkan atau diubah.

## Iterator Mutable

Jika ingin mengubah nilai elemen secara langsung melalui iterator, kita dapat menggunakan method `iter_mut()`.

Contoh:

```rust
fn main() {
    let mut angka = vec![1, 2, 3];

    for n in angka.iter_mut() {
        *n *= 2;
    }

    println!("{:?}", angka);
}
```

Output:

```text
[2, 4, 6]
```

Berbeda dengan `iter()`, method `iter_mut()` menghasilkan mutable reference.

Operator `*` digunakan untuk mengakses nilai yang direferensikan sehingga kita dapat mengubahnya.

## Mengonsumsi Iterator

Rust menyediakan berbagai method untuk memproses iterator.

Beberapa method yang sering digunakan antara lain:

| Method | Fungsi |
| --- | --- |
| `next()` | Mengambil elemen berikutnya. |
| `map()` | Mengubah setiap elemen. |
| `filter()` | Menyaring elemen berdasarkan kondisi. |
| `collect()` | Mengumpulkan hasil iterator menjadi collection. |
| `sum()` | Menjumlahkan seluruh elemen. |

Berikut contoh penggunaannya:

```rust
fn main() {
    let angka = vec![1, 2, 3, 4, 5];

    // Menghitung jumlah seluruh angka
    let total: i32 = angka.iter().sum();

    println!("Total: {}", total);

    // Mengalikan setiap angka dengan 2
    let hasil: Vec<i32> = angka
        .iter()
        .map(|x| x * 2)
        .collect();

    println!("Hasil map: {:?}", hasil);

    // Mengambil angka genap
    let genap: Vec<i32> = angka
        .iter()
        .filter(|&&x| x % 2 == 0)
        .copied()
        .collect();

    println!("Angka genap: {:?}", genap);
}
```

Output:

```text
Total: 15
Hasil map: [2, 4, 6, 8, 10]
Angka genap: [2, 4]
```

Pada contoh tersebut:

- `sum()` menghitung total seluruh angka.
- `map()` menghasilkan nilai baru dari setiap elemen.
- `filter()` memilih elemen yang memenuhi kondisi.
- `copied()` menyalin nilai dari reference.
- `collect()` mengumpulkan hasil menjadi `Vec`.

## Iterator dengan `next()`

Selain menggunakan perulangan `for`, kita juga dapat mengambil elemen iterator secara manual menggunakan method `next()`.

Contoh:

```rust
fn main() {
    let angka = vec![100, 200, 300];
    let mut iter = angka.iter();

    println!("{:?}", iter.next());
    println!("{:?}", iter.next());
    println!("{:?}", iter.next());
    println!("{:?}", iter.next());
}
```

Output:

```text
Some(100)
Some(200)
Some(300)
None
```

Method `next()` mengembalikan nilai bertipe `Option`.

Ada dua kemungkinan hasil:

- `Some(value)`: iterator berhasil mendapatkan elemen.
- `None`: tidak ada lagi elemen yang dapat diambil.

Setiap pemanggilan `next()` akan melanjutkan posisi iterator ke elemen berikutnya.

## Lazy Evaluation

Salah satu karakteristik penting iterator di Rust adalah **Lazy Evaluation**.

Artinya, operasi seperti `map()` dan `filter()` tidak langsung dijalankan ketika dipanggil.

Operasi tersebut baru dieksekusi ketika iterator dikonsumsi, misalnya menggunakan `collect()`, `sum()`, atau perulangan `for`.

Contoh:

```rust
fn main() {
    let angka = vec![1, 2, 3];

    let iter = angka.iter().map(|x| {
        println!("Memproses angka: {}", x);
        x * 2
    });

    // Proses map belum dijalankan.
    // Iterator baru dikonsumsi pada collect().
    let hasil: Vec<i32> = iter.collect();

    println!("Hasil: {:?}", hasil);
}
```

Output:

```text
Memproses angka: 1
Memproses angka: 2
Memproses angka: 3
Hasil: [2, 4, 6]
```

Pada contoh tersebut, proses di dalam `map()` baru dijalankan ketika `collect()` dipanggil.

Karakteristik ini membuat iterator dapat menyusun beberapa operasi pemrosesan data tanpa harus langsung membuat collection baru pada setiap tahap.

## Kesimpulan

Iterator merupakan fitur penting dalam Rust untuk memproses data dalam collection secara efisien.

Beberapa hal yang telah dipelajari:

- `iter()` digunakan untuk membaca elemen melalui reference.
- `iter_mut()` digunakan untuk mengubah elemen collection.
- `map()` digunakan untuk mentransformasikan setiap elemen.
- `filter()` digunakan untuk menyaring data berdasarkan kondisi.
- `collect()` digunakan untuk mengumpulkan hasil iterator.
- `sum()` digunakan untuk menghitung total nilai.
- `next()` digunakan untuk mengambil elemen berikutnya secara manual.
- **Lazy Evaluation** membuat operasi iterator hanya dijalankan ketika hasilnya dibutuhkan.

Dengan memahami iterator, kita dapat menulis kode Rust yang lebih ringkas, fleksibel, dan efisien ketika bekerja dengan berbagai jenis collection.

Materi selanjutnya: **Closure** di Rust.
