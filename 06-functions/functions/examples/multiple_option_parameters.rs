fn main() {
    create_user(Some("Andi"), Some(25), Some("Jakarta"));
    create_user(Some("Budi"), None, None);
    create_user(None, Some(30), None);
    create_user(None, None, None);
}

fn create_user(name: Option<&str>, age: Option<u8>, city: Option<&str>) {
    let name = name.unwrap_or("Guest");
    let age = age.unwrap_or(18);
    let city = city.unwrap_or("Unknown");

    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("City: {}", city);
}
