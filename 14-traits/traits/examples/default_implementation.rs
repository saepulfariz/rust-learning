trait Greet {
    fn say_hello(&self) {
        println!("Hello dari trait!");
    }
}

struct Robot;

impl Greet for Robot {}

fn main() {
    let robot = Robot;

    robot.say_hello();
}
