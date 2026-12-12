struct Person {
    name: String,
    age: u32,
}

trait Deskripsi {
    fn deskripsi(&self) -> String;
}

impl Deskripsi for Person {
    fn deskripsi(&self) -> String {
        format!("{} berusia {}", self.name, self.age)
    }
}

fn main() {
    let user = Person {
        name: String::from("Andi"),
        age: 25,
    };

    println!("{}", user.deskripsi());
}
