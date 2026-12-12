#[allow(dead_code)]
enum OrderStatus {
    Pending,
    Processing,
    Completed,
}

fn main() {
    let status = OrderStatus::Processing;

    match status {
        OrderStatus::Pending => {
            println!("Pesanan sedang menunggu");
        }
        OrderStatus::Processing => {
            println!("Pesanan sedang diproses");
        }
        OrderStatus::Completed => {
            println!("Pesanan selesai");
        }
    }
}
