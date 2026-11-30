// Print struct
#[derive(Debug)]
struct Person {
    name: String,
    age: u32,
    email: String,
}

fn main() {
    let person = Person {
        name: String::from("Alice"),
        age: 30,
        email: String::from("alice@example.com"),
    };

    println!("{:?}", person);     // One-line output
    println!("{:#?}", person);    // Pretty-printed output
}
