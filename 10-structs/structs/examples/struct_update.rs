struct Person {
    name: String,
    age: u32,
    is_active: bool,
}

fn main() {
    let user1 = Person {
        name: String::from("Dewi"),
        age: 27,
        is_active: true,
    };

    let user2 = Person {
        name: String::from("Eka"),
        ..user1
    };

    println!(
        "{} berusia {} (aktif: {})",
        user2.name, user2.age, user2.is_active
    );
}
