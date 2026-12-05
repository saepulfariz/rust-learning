# Belajar Rust Dasar #6: Function (Fungsi)

## Daftar Isi

- [Mengenal Function](#mengenal-function)
- [Membuat Fungsi Sederhana](#membuat-fungsi-sederhana)
- [Fungsi dengan Parameter](#fungsi-dengan-parameter)
- [Fungsi dengan Return Value](#fungsi-dengan-return-value)
- [Menggunakan Keyword `return`](#menggunakan-keyword-return)
- [Fungsi dengan Beberapa Parameter](#fungsi-dengan-beberapa-parameter)
- [Fungsi dengan Parameter Opsional (`Option`)](#fungsi-dengan-parameter-opsional-option)
- [Kesimpulan](#kesimpulan)

## Mengenal Function

Function atau fungsi merupakan sekumpulan instruksi yang dibuat untuk menjalankan tugas tertentu. Dengan menggunakan fungsi, kode program dapat dibagi menjadi beberapa bagian yang lebih kecil sehingga lebih mudah dipahami, dikelola, dan digunakan kembali.

Dalam bahasa pemrograman Rust, fungsi didefinisikan menggunakan keyword `fn`.

Secara umum, fungsi di Rust dapat memiliki beberapa karakteristik:

- Tidak menerima parameter.
- Menerima satu atau beberapa parameter.
- Mengembalikan sebuah nilai.
- Tidak mengembalikan nilai secara eksplisit.

Mari kita pelajari penggunaannya melalui beberapa contoh.

## Membuat Fungsi Sederhana

Fungsi sederhana tidak membutuhkan parameter maupun nilai kembalian.

Contoh:

```rust
fn main() {
    say_hello();
}

fn say_hello() {
    println!("Halo, selamat belajar Rust!");
}
```

Penjelasan:

- `fn` digunakan untuk mendeklarasikan fungsi.
- `say_hello` merupakan nama fungsi.
- `main()` adalah fungsi utama yang pertama kali dijalankan.
- `say_hello()` digunakan untuk memanggil fungsi yang telah dibuat.
- `println!` menampilkan teks ke terminal.

Output:

```text
Halo, selamat belajar Rust!
```

## Fungsi dengan Parameter

Fungsi dapat menerima data dari luar melalui parameter. Parameter memungkinkan sebuah fungsi menjalankan tugas menggunakan nilai yang berbeda-beda.

Dalam Rust, setiap parameter harus memiliki tipe data yang ditentukan secara eksplisit.

Contoh:

```rust
fn main() {
    greet("Andi");
    greet("Budi");
}

fn greet(name: &str) {
    println!("Halo, {}!", name);
}
```

Penjelasan:

Pada fungsi `greet`, terdapat parameter bernama `name` dengan tipe `&str`.

Ketika fungsi dipanggil, nilai string diberikan sebagai argumen. Fungsi kemudian menampilkan sapaan berdasarkan nilai tersebut.

Output:

```text
Halo, Andi!
Halo, Budi!
```

## Fungsi dengan Return Value

Selain menerima parameter, fungsi juga dapat menghasilkan nilai yang nantinya digunakan oleh bagian program lainnya.

Rust menggunakan simbol `->` untuk menentukan tipe data nilai yang dikembalikan oleh sebuah fungsi.

Contoh:

```rust
fn main() {
    let hasil = tambah(5, 7);

    println!("Hasil penjumlahan: {}", hasil);
}

fn tambah(a: i32, b: i32) -> i32 {
    a + b
}
```

Penjelasan:

- Parameter `a` dan `b` menggunakan tipe data `i32`.
- Tanda `-> i32` menunjukkan bahwa fungsi menghasilkan nilai bertipe `i32`.
- Ekspresi `a + b` menjadi nilai yang dikembalikan oleh fungsi.

Rust memiliki aturan bahwa ekspresi terakhir tanpa tanda titik koma (`;`) dapat menjadi nilai kembalian fungsi.

Output:

```text
Hasil penjumlahan: 12
```

## Menggunakan Keyword `return`

Rust menyediakan keyword `return` untuk mengembalikan nilai secara eksplisit.

Penggunaan `return` berguna ketika fungsi perlu mengakhiri proses lebih awal berdasarkan kondisi tertentu.

Contoh:

```rust
fn main() {
    let hasil = bagi(10, 0);

    println!("Hasil: {}", hasil);
}

fn bagi(a: i32, b: i32) -> i32 {
    if b == 0 {
        return 0;
    }

    a / b
}
```

Penjelasan:

Pada fungsi `bagi`, terdapat pemeriksaan untuk memastikan nilai pembagi tidak sama dengan nol.

Jika `b` bernilai `0`, fungsi langsung mengembalikan nilai `0` menggunakan keyword `return`.

Jika tidak, proses pembagian akan dilakukan.

Output:

```text
Hasil: 0
```

> **Catatan:** Contoh ini menggunakan nilai `0` sebagai penanda sederhana. Dalam aplikasi yang lebih kompleks, Rust menyediakan tipe `Result` untuk menangani kemungkinan kegagalan operasi.

## Fungsi dengan Beberapa Parameter

Sebuah fungsi dapat memiliki lebih dari satu parameter. Setiap parameter harus memiliki nama dan tipe data masing-masing.

Contoh:

```rust
fn main() {
    let luas = hitung_luas(5, 10);

    println!("Luas persegi panjang: {}", luas);
}

fn hitung_luas(panjang: i32, lebar: i32) -> i32 {
    panjang * lebar
}
```

Penjelasan:

Fungsi `hitung_luas` memiliki dua parameter:

- `panjang`: menyimpan ukuran panjang.
- `lebar`: menyimpan ukuran lebar.

Kedua parameter menggunakan tipe data `i32`.

Fungsi tersebut mengalikan kedua nilai dan mengembalikan hasilnya.

Output:

```text
Luas persegi panjang: 50
```

## Fungsi dengan Parameter Opsional (`Option`)

Rust tidak memiliki fitur *default parameter* secara langsung seperti beberapa bahasa lain. Sebagai gantinya, Rust menyediakan enum `Option<T>` untuk merepresentasikan nilai yang bersifat opsional:

- `Some(nilai)`: Jika argumen diberikan.
- `None`: Jika argumen tidak diberikan.

Kita bisa menggunakan method `.unwrap_or(nilai_default)` untuk menetapkan nilai bawaan ketika argumen bernilai `None`.

### Satu Parameter Opsional

Contoh:

```rust
fn main() {
    ucapan(Some("Alice"));
    ucapan(None);
}

fn ucapan(name: Option<&str>) {
    let name = name.unwrap_or("Guest");

    println!("Hello, {}!", name);
}
```

Output:

```text
Hello, Alice!
Hello, Guest!
```

### Beberapa Parameter Opsional

Kita juga dapat menggabungkan beberapa parameter `Option<T>` dalam satu fungsi:

```rust
fn main() {
    create_user(Some("Andi"), Some(25), Some("Jakarta"));
    create_user(Some("Budi"), None, None);
    create_user(None, Some(30), None);
    create_user(None, None, None);
}

fn create_user(name: Option<&str>, age: Option<u8>, city: Option<&str>) {
    let name = name.unwrap_or("Guest");
    let age = age.unwrap_or(18);
    let city = city.unwrap_or("Unknown");

    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("City: {}", city);
}
```

Output:

```text
Name: Andi
Age: 25
City: Jakarta
Name: Budi
Age: 18
City: Unknown
Name: Guest
Age: 30
City: Unknown
Name: Guest
Age: 18
City: Unknown
```

## Kesimpulan

Pada materi ini, kita telah mempelajari dasar penggunaan fungsi dalam bahasa pemrograman Rust.

Beberapa konsep penting yang perlu diingat:

- Keyword `fn` digunakan untuk membuat fungsi.
- Fungsi dapat dipanggil dari fungsi lainnya.
- Parameter digunakan untuk mengirimkan data ke fungsi.
- Setiap parameter wajib memiliki tipe data.
- Simbol `->` digunakan untuk menentukan tipe nilai kembalian.
- Ekspresi terakhir tanpa titik koma dapat menjadi return value.
- Keyword `return` dapat digunakan untuk mengembalikan nilai secara eksplisit.
- `Option<T>` bersama `.unwrap_or()` dapat digunakan untuk membuat parameter opsional dengan nilai default.

Fungsi merupakan salah satu konsep dasar yang sangat penting dalam pengembangan aplikasi. Dengan memahami fungsi, kita dapat menyusun program Rust menjadi lebih modular, terstruktur, dan mudah dikembangkan.

Materi selanjutnya: **Ownership** di Rust.
