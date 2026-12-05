fn main() {
    ucapan(Some("Alice"));
    ucapan(None);
}

fn ucapan(name: Option<&str>) {
    let name = name.unwrap_or("Guest");

    println!("Hello, {}!", name);
}
