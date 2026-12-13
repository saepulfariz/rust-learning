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

    tokio::join!(tugas_pertama, tugas_kedua);

    println!("Semua tugas telah selesai");
}
