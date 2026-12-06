struct Person {
    name: String,
    age: u32,
    is_active: bool,
}

fn main() {
    let mut user = Person {
        name: String::from("Budi"),
        age: 30,
        is_active: false,
    };

    user.age = 31;

    println!(
        "Nama: {}, Umur terbaru: {}, Aktif: {}",
        user.name, user.age, user.is_active
    );
}
