# Belajar Rust Dasar #20: Concurrency

## Daftar Isi

- [Pengenalan Concurrency](#pengenalan-concurrency)
- [Thread](#thread)
- [Channel](#channel)
- [Shared State dengan Mutex](#shared-state-dengan-mutex)
- [Asynchronous Programming dengan Async/Await](#asynchronous-programming-dengan-asyncawait)
- [Kesimpulan](#kesimpulan)

## Pengenalan Concurrency

**Concurrency** merupakan konsep dalam pemrograman yang memungkinkan sebuah program menangani beberapa pekerjaan dalam periode waktu yang saling tumpang tindih.

Sebagai contoh, sebuah aplikasi dapat melakukan beberapa pekerjaan sekaligus, seperti membaca file, memproses data, dan menunggu respons dari server tanpa harus menghentikan seluruh aktivitas program.

Dalam Rust, concurrency menjadi salah satu fitur penting karena bahasa ini memiliki sistem ownership dan borrowing yang membantu menjaga keamanan akses data ketika beberapa pekerjaan berjalan bersamaan.

Rust dikenal dengan konsep **Fearless Concurrency**, yaitu pendekatan yang memungkinkan developer membangun aplikasi concurrent dengan perlindungan dari berbagai kesalahan akses memori, termasuk *data race*.

Ada beberapa mekanisme yang dapat digunakan untuk membangun aplikasi concurrent di Rust:

- **Thread**: Menjalankan pekerjaan menggunakan thread terpisah.
- **Channel**: Mengirimkan data antar-thread.
- **Mutex**: Mengatur akses bersama terhadap data.
- **Async/Await**: Menjalankan operasi asynchronous secara efisien.

Mari kita pelajari masing-masing konsep tersebut.

## Thread

**Thread** merupakan unit eksekusi yang memungkinkan sebuah program menjalankan pekerjaan secara independen dari thread lainnya.

Rust menyediakan modul `std::thread` untuk membuat dan mengelola thread.

Kita dapat membuat thread baru menggunakan fungsi `thread::spawn()`.

Contoh:

```rust
use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..5 {
            println!("Thread baru: {}", i);

            thread::sleep(Duration::from_millis(500));
        }
    });

    for i in 1..5 {
        println!("Main thread: {}", i);

        thread::sleep(Duration::from_millis(500));
    }

    handle.join().unwrap();
}
```

Penjelasan:

- `thread::spawn()` digunakan untuk membuat thread baru.
- Closure berisi pekerjaan yang akan dijalankan oleh thread tersebut.
- Thread utama tetap menjalankan perulangan miliknya sendiri.
- `thread::sleep()` memberikan jeda sementara pada thread yang sedang berjalan.
- `handle.join()` membuat thread utama menunggu sampai thread baru selesai.

Karena kedua thread berjalan secara concurrent, urutan pesan yang muncul di terminal dapat berbeda pada setiap eksekusi.

Output ilustrasi:

```text
Main thread: 1
Thread baru: 1
Main thread: 2
Thread baru: 2
Thread baru: 3
Main thread: 3
Main thread: 4
Thread baru: 4
```

Perlu diperhatikan bahwa `join()` penting ketika kita ingin memastikan pekerjaan pada thread baru sudah selesai sebelum program melanjutkan proses berikutnya.

## Channel

Ketika beberapa thread bekerja secara bersamaan, terkadang mereka perlu saling bertukar informasi.

Rust menyediakan mekanisme komunikasi bernama **channel** melalui modul `std::sync::mpsc`.

Channel memiliki dua komponen utama:

- **Sender (`tx`)**: Digunakan untuk mengirim data.
- **Receiver (`rx`)**: Digunakan untuk menerima data.

Contoh:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let pesan = String::from("Halo dari thread baru!");

        tx.send(pesan).unwrap();
    });

    let diterima = rx.recv().unwrap();

    println!("Pesan diterima: {}", diterima);
}
```

Output:

```text
Pesan diterima: Halo dari thread baru!
```

Penjelasan:

- `mpsc::channel()` membuat saluran komunikasi.
- `tx` digunakan untuk mengirim pesan.
- `rx` digunakan untuk menerima pesan.
- `move` memindahkan ownership sender ke dalam closure.
- `send()` mengirimkan data melalui channel.
- `recv()` menunggu sampai pesan tersedia.

Rust juga menyediakan `try_recv()` apabila kita ingin memeriksa pesan tanpa harus menunggu.

Channel sangat berguna ketika kita ingin memisahkan pekerjaan antar-thread sekaligus tetap memungkinkan mereka bertukar data dengan aman.

## Shared State dengan Mutex

Selain bertukar data menggunakan channel, beberapa thread juga dapat mengakses data yang sama.

Namun, akses terhadap data bersama harus diatur agar tidak terjadi perubahan data secara bersamaan yang menyebabkan hasil tidak konsisten.

Rust menyediakan **Mutex** (*Mutual Exclusion*) untuk mengatur akses tersebut.

Mutex memastikan hanya satu thread yang dapat memegang lock untuk mengakses data pada satu waktu.

Contoh:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));

    let mut handles = Vec::new();

    for _ in 0..5 {
        let counter = Arc::clone(&counter);

        let handle = thread::spawn(move || {
            let mut angka = counter.lock().unwrap();

            *angka += 1;
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!(
        "Nilai counter: {}",
        *counter.lock().unwrap()
    );
}
```

Output:

```text
Nilai counter: 5
```

Ada dua konsep penting yang digunakan dalam contoh tersebut:

### `Mutex`

`Mutex::new(0)` membuat sebuah nilai integer yang dilindungi oleh Mutex.

Ketika thread ingin mengubah nilainya, thread harus memperoleh lock terlebih dahulu menggunakan:

```rust
let mut angka = counter.lock().unwrap();
```

Setelah mendapatkan lock, data dapat dimodifikasi melalui referensi mutable:

```rust
*angka += 1;
```

Lock akan dilepaskan secara otomatis ketika guard Mutex tidak lagi digunakan atau keluar dari scope.

### `Arc`

`Arc` merupakan singkatan dari **Atomic Reference Counting**.

`Arc` memungkinkan beberapa thread memiliki referensi terhadap data yang sama dengan pengelolaan jumlah referensi secara aman.

Kita menggunakan:

```rust
let counter = Arc::new(Mutex::new(0));
```

Kemudian setiap thread mendapatkan referensinya sendiri melalui:

```rust
let counter = Arc::clone(&counter);
```

Kombinasi `Arc` dan `Mutex` sering digunakan ketika beberapa thread membutuhkan akses bersama terhadap data yang dapat dimodifikasi.

## Asynchronous Programming dengan Async/Await

Selain menggunakan thread, Rust juga mendukung **asynchronous programming**.

Konsep asynchronous memungkinkan sebuah tugas menunggu operasi tertentu tanpa harus membuat thread khusus yang terus-menerus menunggu.

Fitur ini sangat berguna untuk pekerjaan yang banyak melibatkan operasi I/O, misalnya:

- Mengirim HTTP request.
- Mengakses database.
- Membaca file secara asynchronous.
- Berkomunikasi dengan layanan eksternal.

Rust menyediakan keyword `async` dan `await` untuk membangun asynchronous function.

Namun, Rust tidak menyediakan asynchronous runtime bawaan. Kita membutuhkan library tambahan seperti **Tokio** untuk menjalankan *future*.

### Menggunakan Tokio

Pertama, tambahkan dependency berikut pada file `Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

Selanjutnya, buat program asynchronous:

```rust
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let tugas_pertama = async {
        sleep(Duration::from_secs(1)).await;

        println!("Tugas pertama selesai");
    };

    let tugas_kedua = async {
        sleep(Duration::from_secs(2)).await;

        println!("Tugas kedua selesai");
    };

    tokio::join!(
        tugas_pertama,
        tugas_kedua
    );

    println!("Semua tugas telah selesai");
}
```

Output ilustrasi:

```text
Tugas pertama selesai
Tugas kedua selesai
Semua tugas telah selesai
```

Penjelasan:

- `async` digunakan untuk membuat asynchronous block atau function.
- `await` digunakan untuk menunggu penyelesaian sebuah operasi asynchronous.
- `sleep()` memberikan jeda secara asynchronous tanpa memblokir thread runtime.
- `tokio::join!()` menjalankan beberapa future dan menunggu semuanya selesai.
- `#[tokio::main]` menyediakan runtime Tokio untuk menjalankan fungsi utama.

Pada contoh tersebut, kedua tugas dapat berjalan secara concurrent. Total waktu tunggunya kurang lebih mengikuti tugas yang paling lama, bukan menjumlahkan seluruh waktu tunggu secara berurutan.

> **Catatan:** Asynchronous programming dan parallel programming merupakan dua konsep berbeda. *Async* memungkinkan pengelolaan banyak pekerjaan secara efisien, sedangkan *parallelism* berarti pekerjaan benar-benar dieksekusi secara bersamaan pada beberapa inti CPU.

## Kesimpulan

Concurrency merupakan salah satu kemampuan penting dalam Rust yang memungkinkan aplikasi menangani beberapa pekerjaan secara bersamaan.

Dari pembahasan ini, ada beberapa konsep utama yang perlu dipahami:

- **Thread**: Membuat jalur eksekusi terpisah menggunakan `thread::spawn()`.
- **Channel**: Mengirim dan menerima data antar-thread menggunakan `mpsc`.
- **Mutex**: Mengatur akses terhadap data bersama agar tidak dimodifikasi secara bersamaan.
- **Arc**: Membagikan kepemilikan data kepada beberapa thread.
- **Async/Await**: Menangani pekerjaan asynchronous menggunakan future dan runtime seperti Tokio.

Sistem ownership, borrowing, dan type system Rust membantu mencegah berbagai kesalahan yang sering muncul dalam pemrograman concurrent.

Dengan memahami konsep-konsep tersebut, kita memiliki dasar untuk membangun aplikasi Rust yang lebih responsif, efisien, dan aman ketika menangani banyak pekerjaan.

Selamat belajar dan bereksperimen dengan Rust!
