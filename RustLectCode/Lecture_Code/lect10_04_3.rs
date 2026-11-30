// Compose two fallible steps (I/O + parse).
// Use a single error type (Box<dyn Error>) so different error kinds (I/O, parse) can propagate via ?.
// Reads number.txt, trims, parses to i32, prints it; errors bubble up automatically and set a non-zero exit code.

use std::fs;
use std::error::Error;

fn read_number(path: &str) -> Result<i32, Box<dyn Error>> {
    let text = fs::read_to_string(path)?;     // may Err(io::Error)
    let n: i32 = text.trim().parse()?;        // may Err(ParseIntError)
    Ok(n)
}

fn main() -> Result<(), Box<dyn Error>> {
    let n = read_number("number.txt")?;
    println!("Number = {n}");
    Ok(())
}
