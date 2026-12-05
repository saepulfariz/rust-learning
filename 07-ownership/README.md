# Belajar Rust Dasar #7: Ownership

## Daftar Isi

- [Pengenalan Ownership](#pengenalan-ownership)
- [Aturan Dasar Ownership](#aturan-dasar-ownership)
- [Contoh Ownership](#contoh-ownership)
- [Tipe Data dengan Trait `Copy`](#tipe-data-dengan-trait-copy)
- [Ownership dalam Fungsi](#ownership-dalam-fungsi)
- [Ownership dan Return Value](#ownership-dan-return-value)
- [Kesimpulan](#kesimpulan)

## Pengenalan Ownership

Salah satu fitur penting yang membedakan Rust dari banyak bahasa pemrograman lainnya adalah **Ownership**.

Ownership merupakan mekanisme pengelolaan memori yang diterapkan Rust untuk memastikan penggunaan memori tetap aman tanpa membutuhkan _garbage collector_.

Dengan sistem ini, Rust dapat mendeteksi berbagai masalah pengelolaan memori saat proses kompilasi, seperti penggunaan data yang sudah tidak valid dan pembebasan memori secara tidak tepat.

Untuk memahami konsep ini, kita perlu mengenal beberapa aturan dasar yang diterapkan oleh Rust.

## Aturan Dasar Ownership

Rust memiliki tiga aturan utama dalam sistem ownership:

1. Setiap nilai yang dibuat memiliki sebuah _owner_ (pemilik).
2. Dalam satu waktu, sebuah nilai hanya boleh memiliki satu _owner_.
3. Ketika _owner_ keluar dari scope, nilai yang dimilikinya akan di-_drop_ sehingga resource yang digunakan dapat dibebaskan.

Aturan tersebut berlaku secara otomatis dan menjadi bagian penting dari sistem keamanan memori Rust.

## Contoh Ownership

Mari kita mulai dengan contoh sederhana:

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{}", s2);
}
```

Pada contoh tersebut, kita membuat sebuah `String` bernama `s1`, kemudian memberikan nilainya kepada `s2`.

Ketika assignment dilakukan, ownership dari `s1` berpindah ke `s2`. Proses ini dikenal sebagai **move**.

Artinya, setelah ownership berpindah, variabel `s1` tidak dapat digunakan kembali.

Contohnya:

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{}", s2);
    println!("{}", s1); // Error!
}
```

Kode tersebut menghasilkan error karena `s1` sudah tidak memiliki ownership atas data yang sebelumnya dimilikinya.

Hal ini dilakukan untuk mencegah dua variabel mengelola resource yang sama secara tidak aman.

## Tipe Data dengan Trait `Copy`

Tidak semua assignment di Rust memindahkan ownership.

Beberapa tipe data sederhana memiliki trait `Copy`. Ketika nilainya diberikan kepada variabel lain, Rust akan menyalin nilainya sehingga variabel sebelumnya tetap dapat digunakan.

Contohnya:

```rust
fn main() {
    let x = 10;
    let y = x;

    println!("x: {}", x);
    println!("y: {}", y);
}
```

Pada contoh ini, `x` dan `y` sama-sama dapat digunakan karena nilai integer bertipe `i32` memiliki trait `Copy`.

Beberapa tipe data yang umumnya mendukung `Copy` antara lain:

- Integer seperti `i32` dan `u64`.
- Floating-point seperti `f32` dan `f64`.
- Boolean (`bool`).
- Character (`char`).
- Tuple yang seluruh elemennya juga memiliki trait `Copy`.

> **Catatan:** `String` tidak memiliki trait `Copy`, karena pengelolaan datanya melibatkan alokasi memori di heap.

## Ownership dalam Fungsi

Ownership juga berlaku ketika sebuah variabel dikirim sebagai argumen ke dalam fungsi.

Perhatikan contoh berikut:

```rust
fn main() {
    let s = String::from("rust");

    ambil_ownership(s);

    // println!("{}", s); // Error!
}

fn ambil_ownership(teks: String) {
    println!("String: {}", teks);
}
```

Ketika `s` dikirim ke fungsi `ambil_ownership`, ownership berpindah ke parameter `teks`.

Setelah fungsi menerima ownership tersebut, variabel `s` tidak dapat digunakan kembali di dalam `main`.

Hal yang berbeda terjadi ketika kita mengirim tipe data yang memiliki trait `Copy`.

```rust
fn main() {
    let angka = 5;

    cetak(angka);

    println!("Angka masih bisa digunakan: {}", angka);
}

fn cetak(nilai: i32) {
    println!("Nilai: {}", nilai);
}
```

Pada contoh ini, `angka` tetap dapat digunakan setelah fungsi `cetak` dipanggil karena nilai `i32` disalin, bukan dipindahkan.

## Ownership dan Return Value

Selain berpindah melalui assignment dan argumen fungsi, ownership juga dapat dikembalikan melalui return value.

Contohnya:

```rust
fn main() {
    let hasil = kembalikan_string();

    println!("Hasil: {}", hasil);
}

fn kembalikan_string() -> String {
    let teks = String::from("Rust Programming");

    teks
}
```

Fungsi `kembalikan_string` menghasilkan sebuah `String`.

Ketika nilai `teks` dikembalikan, ownership berpindah kepada variabel `hasil` yang menerima return value tersebut.

Dengan demikian, `hasil` dapat digunakan meskipun fungsi `kembalikan_string` sudah selesai dijalankan.

## Kesimpulan

Pada materi ini, kita sudah mempelajari konsep dasar Ownership dalam Rust.

Beberapa hal penting yang perlu diingat:

- Setiap nilai memiliki owner.
- Sebuah nilai hanya memiliki satu owner dalam satu waktu.
- Ketika owner keluar dari scope, resource akan dibebaskan.
- Assignment pada tipe data yang tidak memiliki `Copy` umumnya menyebabkan ownership berpindah (_move_).
- Tipe data yang memiliki `Copy` akan disalin ketika digunakan dalam assignment.
- Ownership dapat berpindah melalui argumen fungsi maupun dikembalikan melalui return value.

Ownership merupakan salah satu konsep fundamental dalam Rust. Dengan memahaminya, kita akan lebih mudah mempelajari konsep berikutnya, yaitu **Borrowing dan References**.

Kedua konsep tersebut memungkinkan kita menggunakan data tanpa harus selalu memindahkan ownership.

Selamat belajar Rust!
