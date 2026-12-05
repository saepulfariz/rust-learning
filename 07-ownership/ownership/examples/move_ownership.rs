fn main() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{}", s2);

    // Hapus komentar di bawah untuk melihat error kompilasi move ownership:
    // println!("{}", s1); // Error: value borrowed here after move
}
