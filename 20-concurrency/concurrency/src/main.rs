use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    println!("=== 1. Thread (std::thread) ===");
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("Thread baru: {}", i);
            thread::sleep(Duration::from_millis(100));
        }
    });
    for i in 1..=3 {
        println!("Main thread: {}", i);
        thread::sleep(Duration::from_millis(100));
    }
    handle.join().unwrap();

    println!("\n=== 2. Channel (mpsc) ===");
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let pesan = String::from("Halo dari thread baru!");
        tx.send(pesan).unwrap();
    });
    let diterima = rx.recv().unwrap();
    println!("Pesan diterima: {}", diterima);

    println!("\n=== 3. Shared State (Arc + Mutex) ===");
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..5 {
        let counter = Arc::clone(&counter);
        let h = thread::spawn(move || {
            let mut angka = counter.lock().unwrap();
            *angka += 1;
        });
        handles.push(h);
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("Nilai counter: {}", *counter.lock().unwrap());

    println!("\n=== 4. Async/Await (Tokio) ===");
    let tugas_pertama = async {
        sleep(Duration::from_millis(200)).await;
        println!("Tugas pertama selesai");
    };
    let tugas_kedua = async {
        sleep(Duration::from_millis(400)).await;
        println!("Tugas kedua selesai");
    };
    tokio::join!(tugas_pertama, tugas_kedua);
    println!("Semua tugas telah selesai");
}
