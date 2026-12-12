enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
}

fn main() {
    let circle = Shape::Circle(10.0);
    let rectangle = Shape::Rectangle(5.0, 8.0);

    match circle {
        Shape::Circle(radius) => {
            println!("Lingkaran dengan jari-jari {}", radius);
        }
        Shape::Rectangle(_, _) => {
            println!("Bukan lingkaran");
        }
    }

    match rectangle {
        Shape::Circle(_) => {
            println!("Bukan persegi panjang");
        }
        Shape::Rectangle(length, width) => {
            println!("Persegi panjang {} x {}", length, width);
        }
    }
}
