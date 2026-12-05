fn main() {
    let numbers: [i32; 3] = [10, 20, 30];

    println!("First number: {}", numbers[0]);
    println!("Second number: {}", numbers[1]);
    println!("Third number: {}", numbers[2]);

    // Array with repeated values
    let scores = [0; 5];
    println!("{:?}", scores);
}
