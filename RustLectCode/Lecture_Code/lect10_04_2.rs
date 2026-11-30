// Parse a string to u16 and report success/error explicitly.

use std::num::ParseIntError;

fn parse_port(s: &str) -> Result<u16, ParseIntError> {
    // Ok(T) on success, Err(E) on failure
    let n: u16 = s.trim().parse()?;           // `?` returns early with Err(...)
    Ok(n)
}

fn main() {
    match parse_port("hello") {
        Ok(port) => println!("Port = {port}"),
        Err(e)   => eprintln!("Invalid port: {e}"),
    }
}
