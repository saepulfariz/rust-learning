fn sapa(nama: &str) {
    println!("Halo, {}!", nama);
}

fn main() {
    let nama = String::from("Andi");

    sapa(&nama);
    sapa("Budi");
}
