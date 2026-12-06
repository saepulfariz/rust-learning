struct Person {
    name: String,
    age: u32,
}

fn main() {
    let name = String::from("Citra");
    let age = 22;

    let user = Person { name, age };

    println!("{} berusia {}", user.name, user.age);
}
