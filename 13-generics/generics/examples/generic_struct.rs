struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let titik1 = Point { x: 10, y: 20 };
    let titik2 = Point { x: 1.5, y: 2.5 };

    println!("Titik 1: ({}, {})", titik1.x, titik1.y);
    println!("Titik 2: ({}, {})", titik2.x, titik2.y);
}
