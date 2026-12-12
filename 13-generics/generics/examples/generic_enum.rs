enum MyOption<T> {
    Some(T),
    None,
}

fn main() {
    let angka = MyOption::Some(100);
    let kosong: MyOption<i32> = MyOption::None;

    match angka {
        MyOption::Some(nilai) => {
            println!("Nilai: {}", nilai);
        }
        MyOption::None => {
            println!("Tidak ada data");
        }
    }

    match kosong {
        MyOption::Some(nilai) => {
            println!("Nilai: {}", nilai);
        }
        MyOption::None => {
            println!("Data kosong");
        }
    }
}
