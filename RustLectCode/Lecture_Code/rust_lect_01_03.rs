use std::io;

fn main() {
    let mut input = String::new();
    println!("Please enter an integer:");

    io::stdin().read_line(&mut input).expect("Failed to read line");
    println!("input: {}", input);
    let integer: i32 = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Please enter a valid integer.");
            return;
        }
        
    };

    println!("You entered the integer: {}", integer);
}
