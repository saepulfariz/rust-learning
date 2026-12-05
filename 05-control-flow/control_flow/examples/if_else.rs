fn main() {
    let number = 7;

    if number < 5 {
        println!("Angka kurang dari 5");
    } else if number == 5 {
        println!("Angka sama dengan 5");
    } else {
        println!("Angka lebih dari 5");
    }

    // if sebagai expression
    let age = 20;

    let status = if age >= 18 {
        "Dewasa"
    } else {
        "Anak-anak"
    };

    println!("Status: {}", status);
}
