fn main() {
    // Loop dengan break
    let mut count = 0;

    loop {
        count += 1;

        println!("Hitungan: {}", count);

        if count == 5 {
            break;
        }
    }

    // Loop dengan continue dan break
    let mut number = 0;

    loop {
        number += 1;

        if number == 3 {
            continue;
        }

        println!("Angka: {}", number);

        if number == 5 {
            break;
        }
    }
}
