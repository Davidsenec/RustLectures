use std::io::{self, Write};


fn main() {
    let mut input = String::new();

    // Print a prompt and flush so it appears before we read:
    print!("Enter your name: ");
    io::stdout().flush().expect("flush failed"); // bring Write into scope to call flush()

    let n = io::stdin().read_line(&mut input).expect("read_line failed"); // appends to `input`
    println!("read_line() returned {n} bytes");

    // `input` includes the newline; use trim_end() if you don't want it
    println!("raw:   {:?}", input);                 // shows the newline
    println!("clean: {}", input.trim_end());        // without newline
}
