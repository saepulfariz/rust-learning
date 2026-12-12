use std::fmt::{Debug, Display};
use std::ops::Add;

struct Person {
    name: String,
    age: u32,
}

trait Deskripsi {
    fn deskripsi(&self) -> String;
}

impl Deskripsi for Person {
    fn deskripsi(&self) -> String {
        format!("{} berusia {}", self.name, self.age)
    }
}

trait Greet {
    fn say_hello(&self) {
        println!("Hello dari trait!");
    }
}

struct Robot;

impl Greet for Robot {}

fn cetak<T: Display>(x: T) {
    println!("Isi: {}", x);
}

fn cetak_info<T: Display + Debug>(x: T) {
    println!("Display: {}", x);
    println!("Debug: {:?}", x);
}

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

fn main() {
    println!("=== 1. Mengimplementasikan Trait ===");
    let user = Person {
        name: String::from("Andi"),
        age: 25,
    };
    println!("{}", user.deskripsi());

    println!("\n=== 2. Default Implementation ===");
    let robot = Robot;
    robot.say_hello();

    println!("\n=== 3. Trait Bound pada Generics ===");
    cetak(42);
    cetak("Rustacean");

    println!("\n=== 4. Multiple Trait Bound ===");
    cetak_info(100);

    println!("\n=== 5. Operator Overloading dengan Trait ===");
    let p1 = Point { x: 1, y: 2 };
    let p2 = Point { x: 3, y: 4 };
    let hasil = p1 + p2;
    println!("{:?}", hasil);
}
