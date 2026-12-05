fn main() {
    // Range eksklusif
    for i in 1..5 {
        println!("Eksklusif i: {}", i);
    }

    // Range inklusif
    for i in 1..=5 {
        println!("Inklusif i: {}", i);
    }

    // Iterasi array
    let arr = [10, 20, 30];

    for value in arr {
        println!("Nilai array: {}", value);
    }
}
