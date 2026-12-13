# Belajar Rust Dasar #19: Closure

## Daftar Isi

- [Pengenalan Closure](#pengenalan-closure)
- [Closure Sederhana](#closure-sederhana)
- [Closure dengan Type Inference](#closure-dengan-type-inference)
- [Closure Menangkap Variabel dari Scope Luar](#closure-menangkap-variabel-dari-scope-luar)
- [Closure dan Iterator](#closure-dan-iterator)
- [Closure dengan Return Value Kompleks](#closure-dengan-return-value-kompleks)
- [Menyimpan Closure dalam Variabel](#menyimpan-closure-dalam-variabel)
- [Kesimpulan](#kesimpulan)

## Pengenalan Closure

Dalam Rust, **closure** merupakan fungsi anonim yang dapat dibuat tanpa mendeklarasikan nama fungsi seperti `fn`.

Closure memiliki kemampuan yang menarik, yaitu dapat mengakses variabel dari lingkungan tempat closure tersebut dibuat. Kemampuan ini membuat closure sangat berguna ketika kita ingin menjalankan operasi tertentu terhadap data.

Closure sering digunakan bersama iterator, terutama ketika bekerja dengan collection seperti `Vec`. Beberapa method iterator yang umum menggunakan closure antara lain:

- `map()` untuk mengubah setiap elemen.
- `filter()` untuk menyaring elemen berdasarkan kondisi.
- `for_each()` untuk menjalankan operasi pada setiap elemen.
- `find()` untuk mencari elemen yang memenuhi kondisi.

Mari kita pelajari penggunaannya melalui beberapa contoh.

## Closure Sederhana

Closure menggunakan tanda pipe (`||`) untuk mendefinisikan parameter. Setelah parameter, kita dapat menuliskan ekspresi atau blok kode yang akan dijalankan.

Contoh:

```rust
fn main() {
    let tambah = |a: i32, b: i32| -> i32 {
        a + b
    };

    let hasil = tambah(2, 3);

    println!("Hasil: {}", hasil);
}
```

Output:

```text
Hasil: 5
```

Penjelasan:

- `tambah` merupakan variabel yang menyimpan closure.
- `a` dan `b` adalah parameter bertipe `i32`.
- Operasi `a + b` menjadi nilai yang dikembalikan.
- Closure dipanggil seperti fungsi biasa menggunakan tanda kurung.

Dengan cara ini, kita dapat membuat fungsi sederhana tanpa harus mendeklarasikan fungsi baru menggunakan `fn`.

## Closure dengan Type Inference

Rust memiliki fitur *type inference* yang memungkinkan compiler menentukan tipe data berdasarkan penggunaannya.

Oleh karena itu, kita tidak selalu harus menuliskan tipe parameter dan return value pada closure.

Contoh:

```rust
fn main() {
    let kali = |x, y| x * y;

    println!("3 * 4 = {}", kali(3, 4));
}
```

Output:

```text
3 * 4 = 12
```

Pada contoh tersebut, Rust menyimpulkan tipe parameter berdasarkan pemanggilan closure.

Ketika closure pertama kali digunakan dengan nilai bertipe `i32`, compiler akan menentukan tipe parameter yang sesuai.

Perlu diperhatikan bahwa tipe closure ditentukan ketika compiler melakukan proses inferensi. Closure yang sama tidak dapat digunakan dengan tipe parameter berbeda secara sembarangan.

## Closure Menangkap Variabel dari Scope Luar

Salah satu kelebihan closure adalah kemampuannya menggunakan variabel yang berada di luar blok closure.

Contoh:

```rust
fn main() {
    let factor = 10;

    let multiply = |x| x * factor;

    println!("5 * 10 = {}", multiply(5));
}
```

Output:

```text
5 * 10 = 50
```

Pada contoh tersebut, closure `multiply` menggunakan variabel `factor` meskipun variabel tersebut tidak diberikan sebagai parameter.

Hal ini dapat dilakukan karena closure dapat menangkap variabel dari lingkungan tempat closure dibuat.

Rust memiliki beberapa cara closure menangkap variabel:

- Borrow secara immutable menggunakan referensi `&T`.
- Borrow secara mutable menggunakan referensi `&mut T`.
- Mengambil kepemilikan nilai menggunakan `move`.

Contoh menggunakan `move`:

```rust
fn main() {
    let nama = String::from("Rust");

    let tampilkan = move || {
        println!("Belajar {}", nama);
    };

    tampilkan();
}
```

Keyword `move` membuat closure mengambil kepemilikan nilai yang digunakan dari lingkungan luarnya sesuai aturan ownership Rust.

## Closure dan Iterator

Closure sangat berguna ketika dikombinasikan dengan iterator.

Kita dapat memproses sekumpulan data tanpa harus menulis perulangan secara manual.

Contoh berikut menggunakan `map()` dan `filter()`:

```rust
fn main() {
    let angka = vec![1, 2, 3, 4, 5];

    let hasil: Vec<i32> = angka
        .iter()
        .map(|x| x * 2)
        .filter(|x| *x > 5)
        .collect();

    println!("Hasil: {:?}", hasil);
}
```

Output:

```text
Hasil: [6, 8, 10]
```

Penjelasan proses:

- `iter()` membuat iterator untuk membaca elemen dalam vector.
- `map()` mengalikan setiap elemen dengan angka `2` dan menghasilkan nilai `i32` baru.
- `filter()` mempertahankan nilai yang lebih besar dari `5`.
- `collect()` mengumpulkan hasil iterator menjadi vector baru.

Penggunaan closure membuat proses manipulasi data menjadi lebih ringkas dan mudah dibaca.

## Closure dengan Return Value Kompleks

Closure tidak terbatas pada pengembalian nilai sederhana seperti angka atau string.

Kita juga dapat mengembalikan tuple yang berisi beberapa nilai sekaligus.

Contoh:

```rust
fn main() {
    let buat_pair = |a, b| (a, b);

    let hasil = buat_pair(1, "Rust");

    println!("Pair: {:?}", hasil);
}
```

Output:

```text
Pair: (1, "Rust")
```

Closure `buat_pair` menerima dua parameter dan mengembalikannya sebagai tuple.

Rust akan menentukan tipe data tuple berdasarkan nilai yang diberikan ketika closure dipanggil.

Konsep ini berguna ketika kita ingin menggabungkan beberapa nilai menjadi satu hasil tanpa perlu membuat `struct` baru.

## Menyimpan Closure dalam Variabel

Closure dapat disimpan dalam variabel sehingga bisa dipanggil berulang kali.

Contoh:

```rust
fn main() {
    let tambah_satu = |x: i32| x + 1;
    let kali_dua = |x: i32| x * 2;

    println!("5 + 1 = {}", tambah_satu(5));
    println!("5 * 2 = {}", kali_dua(5));
}
```

Output:

```text
5 + 1 = 6
5 * 2 = 10
```

Pada contoh tersebut terdapat dua closure dengan operasi berbeda:

- `tambah_satu` menambahkan nilai dengan angka `1`.
- `kali_dua` mengalikan nilai dengan angka `2`.

Masing-masing closure memiliki tipe unik yang ditentukan oleh compiler.

Jika ingin menyimpan beberapa closure dalam satu collection, kita perlu memperhatikan bahwa setiap closure memiliki tipe yang berbeda. Salah satu solusinya adalah menggunakan *trait object* seperti `Box<dyn Fn(i32) -> i32>`.

Contoh:

```rust
fn main() {
    let operasi: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|x| x + 1),
        Box::new(|x| x * 2),
    ];

    for fungsi in operasi {
        println!("{}", fungsi(5));
    }
}
```

Output:

```text
6
10
```

Dengan menggunakan trait `Fn`, beberapa closure dengan tipe konkret berbeda dapat disimpan dalam satu vector selama memiliki signature yang sesuai.

## Kesimpulan

Closure merupakan fitur penting dalam bahasa pemrograman Rust yang memungkinkan kita membuat fungsi anonim secara praktis.

Beberapa konsep utama yang perlu dipahami:

- Closure dapat dibuat menggunakan sintaks `|parameter| ekspresi`.
- Closure dapat disimpan dalam variabel dan dipanggil seperti fungsi.
- Rust mendukung *type inference* untuk menentukan tipe parameter closure.
- Closure dapat menangkap variabel dari scope luar.
- Keyword `move` dapat digunakan untuk memindahkan ownership ke dalam closure.
- Closure sering digunakan bersama iterator seperti `map()`, `filter()`, dan `collect()`.

Dengan memahami closure, kita dapat menulis kode Rust yang lebih fleksibel, ringkas, dan mudah dipelihara.

Pada pembahasan berikutnya, kita dapat melanjutkan ke topik **Concurrency** di Rust, yaitu bagaimana menjalankan beberapa pekerjaan secara bersamaan menggunakan thread dan berbagai mekanisme komunikasi antarproses.

Selamat belajar Rust!
