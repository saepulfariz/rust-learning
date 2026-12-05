fn main() {
    greet("Andi");
    greet("Budi");
}

fn greet(name: &str) {
    println!("Halo, {}!", name);
}
