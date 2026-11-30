use std::io;  // Import the io library

fn main() {
    println!("Please enter your name:");

    let mut input = String::new(); 			// Create a mutable string to store the input

    // Read a line from stdin and store it in 'input'
    match io::stdin().read_line(&mut input) {
        Ok(_) => {
            println!("Hello, {}!", input.trim()); 		// Print the input, use trim() to remove any newline character
        },
        Err(error) => {
            println!("Error reading from stdin: {}", error); 	// Handle potential errors
        }
    }
}