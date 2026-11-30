use std::io::{self, Write};
use std::thread;
use std::time::Duration;

fn main() {
    // Example 1: Basic flush after print without newline
    print!("Enter your name: ");
    io::stdout().flush().unwrap();
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    println!("Hello, {}!", input.trim());

    // Example 2: Progress indicator
    print!("Loading");
    for _ in 0..5 {
        print!(".");
        io::stdout().flush().unwrap(); // Force immediate output
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    println!(" Done!");

     // Example 3: Spinning animation
         let spinner = ['|', '/', '-', '\\'];
        print!("Processing ");
    
        for i in 0..20 {
            print!("\rProcessing {}", spinner[i % 4]);
            io::stdout().flush().unwrap();
            thread::sleep(Duration::from_millis(150));
        }
        println!(" Done!\n");
    

    // Example 4: Multiple print statements on same line
    print!("Processing: ");
    for i in 1..=10 {
        print!("{} ", i);
        io::stdout().flush().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    println!("\nFinished!");

    // Example 5: Writing to stdout directly
    io::stdout().write_all(b"Raw bytes written\n").unwrap();
    io::stdout().flush().unwrap();
}
