//Field Update Syntax: ..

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

    let new_person = Person {
        age: 25,
        ..person
    };

    println!("{:?}", new_person);
}
