struct Point {
    x: i32,
    y: i32,
}

#[allow(dead_code)]
enum Message {
    Quit,
    Move(Point),
    Write(String),
}

fn handle(message: Message) {
    match message {
        Message::Quit => println!("Keluar"),
        Message::Move(point) => println!("Pindah ke {}, {}", point.x, point.y),
        Message::Write(text) => println!("Pesan: {}", text),
    }
}

fn main() {
    let message1 = Message::Quit;
    let message2 = Message::Move(Point { x: 10, y: 20 });
    let message3 = Message::Write(String::from("Halo Rust"));

    handle(message1);
    handle(message2);
    handle(message3);
}
