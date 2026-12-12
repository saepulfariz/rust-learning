struct Pair<T, U> {
    first: T,
    second: U,
}

fn main() {
    let data1 = Pair {
        first: 10,
        second: "Rust",
    };

    let data2 = Pair {
        first: 3.14,
        second: true,
    };

    println!("Data 1: {}, {}", data1.first, data1.second);
    println!("Data 2: {}, {}", data2.first, data2.second);
}
