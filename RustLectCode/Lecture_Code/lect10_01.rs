use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // List argumjent
    for argument in &args {
        println!("[{}]", argument);
    }

    // Check if we have the correct number of arguments
    if args.len() != 4 {
        eprintln!("Usage: {} hello <number> <code>", args[0]);
        eprintln!("Example: {} hello 5 0", args[0]);
        process::exit(1);
    }
    
    // Check if the first argument is "hello"
    if args[1] != "hello" {
        eprintln!("First argument must be 'hello'");
        eprintln!("Usage: {} hello <number>", args[0]);
        process::exit(1);
    }
    
    // Parse the number argument
    let count = match args[2].parse::<u32>() {
        Ok(num) => num,
        Err(_) => {
            eprintln!("Error: '{}' is not a valid number", args[2]);
            eprintln!("Usage: {} hello <number>", args[0]);
            process::exit(1);
        }
    };
    
    // Print "hello" the specified number of times
    let code = match args[3].parse::<i32>() {
        Ok(num) => num,
        Err(_) => {
            eprintln!("Error: '{}' is not a valid number", args[2]);
            eprintln!("Usage: {} hello <number>", args[0]);
            process::exit(1);
        }
    };
    for _ in 0..count {
        println!("hello");
    }

    std::process::exit(code);
}