fn main() {
    println!("=== 1. If / Else ===");
    let number = 7;
    if number < 5 {
        println!("Angka kurang dari 5");
    } else if number == 5 {
        println!("Angka sama dengan 5");
    } else {
        println!("Angka lebih dari 5");
    }

    let age = 20;
    let status = if age >= 18 { "Dewasa" } else { "Anak-anak" };
    println!("Status: {}", status);

    println!("\n=== 2. Loop (break & continue) ===");
    let mut count = 0;
    loop {
        count += 1;
        if count == 3 {
            continue;
        }
        println!("Hitungan: {}", count);
        if count == 5 {
            break;
        }
    }

    println!("\n=== 3. While ===");
    let mut countdown = 3;
    while countdown > 0 {
        println!("Countdown: {}", countdown);
        countdown -= 1;
    }
    println!("Go!");

    println!("\n=== 4. For (Range & Array) ===");
    for i in 1..5 {
        println!("Range eksklusif i: {}", i);
    }
    for i in 1..=5 {
        println!("Range inklusif i: {}", i);
    }
    let arr = [10, 20, 30];
    for value in arr {
        println!("Nilai array: {}", value);
    }

    println!("\n=== 5. Match ===");
    let choice = 2;
    match choice {
        1 => println!("Satu"),
        2 | 3 => println!("Dua atau Tiga"),
        4..=10 => println!("Antara 4 sampai 10"),
        _ => println!("Selain itu"),
    }
}
