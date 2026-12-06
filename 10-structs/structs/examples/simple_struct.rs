struct Person {
    name: String,
    age: u32,
    is_active: bool,
}

fn main() {
    let user = Person {
        name: String::from("Andi"),
        age: 25,
        is_active: true,
    };

    println!(
        "Nama: {}, Umur: {}, Aktif: {}",
        user.name, user.age, user.is_active
    );
}
