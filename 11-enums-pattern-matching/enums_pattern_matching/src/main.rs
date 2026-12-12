#[allow(dead_code)]
enum OrderStatus {
    Pending,
    Processing,
    Completed,
}

enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
}

struct Point {
    x: i32,
    y: i32,
}

enum Message {
    Quit,
    Move(Point),
    Write(String),
}

fn process_message(msg: Message) {
    match msg {
        Message::Quit => println!("Keluar"),
        Message::Move(point) => println!("Pindah ke {}, {}", point.x, point.y),
        Message::Write(text) => println!("Pesan: {}", text),
    }
}

fn main() {
    println!("=== 1. Membuat Enum ===");
    let status = OrderStatus::Processing;
    match status {
        OrderStatus::Pending => println!("Pesanan sedang menunggu"),
        OrderStatus::Processing => println!("Pesanan sedang diproses"),
        OrderStatus::Completed => println!("Pesanan selesai"),
    }

    println!("\n=== 2. Enum dengan Data ===");
    let circle = Shape::Circle(10.0);
    let rectangle = Shape::Rectangle(5.0, 8.0);

    match circle {
        Shape::Circle(radius) => println!("Lingkaran dengan jari-jari {}", radius),
        Shape::Rectangle(_, _) => println!("Bukan lingkaran"),
    }
    match rectangle {
        Shape::Circle(_) => println!("Bukan persegi panjang"),
        Shape::Rectangle(length, width) => println!("Persegi panjang {} x {}", length, width),
    }

    println!("\n=== 3. Enum dengan Struct ===");
    process_message(Message::Quit);
    process_message(Message::Move(Point { x: 10, y: 20 }));
    process_message(Message::Write(String::from("Halo Rust")));

    println!("\n=== 4. Pattern Matching dengan match ===");
    let number = 3;
    match number {
        1 => println!("Satu"),
        2 | 3 => println!("Dua atau Tiga"),
        4..=10 => println!("Antara 4 sampai 10"),
        _ => println!("Selain itu"),
    }

    println!("\n=== 5. Pattern Matching dengan if let ===");
    let opt = Some(5);
    if let Some(val) = opt {
        println!("Angka: {}", val);
    } else {
        println!("Bukan angka");
    }
}
