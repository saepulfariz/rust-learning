fn main() {
    let person: (&str, i32, bool) = ("Andi", 25, true);

    println!("Name: {}", person.0);
    println!("Age: {}", person.1);
    println!("Active: {}", person.2);

    // Tuple destructuring
    let (name, age, is_active) = person;

    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("Active: {}", is_active);
}
