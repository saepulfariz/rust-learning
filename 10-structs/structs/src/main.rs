struct Person {
    name: String,
    age: u32,
    is_active: bool,
}

struct ShortPerson {
    name: String,
    age: u32,
}

struct Color(i32, i32, i32);

struct Marker;

fn main() {
    println!("=== 1. Struct Sederhana ===");
    let user = Person {
        name: String::from("Andi"),
        age: 25,
        is_active: true,
    };
    println!(
        "Nama: {}, Umur: {}, Aktif: {}",
        user.name, user.age, user.is_active
    );

    println!("\n=== 2. Struct Mutable ===");
    let mut mut_user = Person {
        name: String::from("Budi"),
        age: 30,
        is_active: false,
    };
    mut_user.age = 31;
    println!("{} umur terbaru: {}", mut_user.name, mut_user.age);

    println!("\n=== 3. Shorthand Field Initialization ===");
    let name = String::from("Citra");
    let age = 22;
    let short_user = ShortPerson { name, age };
    println!("{} berusia {}", short_user.name, short_user.age);

    println!("\n=== 4. Struct Update Syntax ===");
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

    println!("\n=== 5. Tuple Struct ===");
    let black = Color(0, 0, 0);
    println!("Warna: {}, {}, {}", black.0, black.1, black.2);

    println!("\n=== 6. Unit-Like Struct ===");
    let _marker = Marker;
    println!("Unit-like struct Marker berhasil dibuat.");
}
