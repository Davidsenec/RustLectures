// Add context to an I/O error.
// map_err wraps the original io::Error with a message reading {path}: … while preserving e.kind().
// prints file length on success; on error shows your contextual message.

use std::fs;
use std::io;

fn read_config(path: &str) -> Result<String, io::Error> {
    fs::read_to_string(path).map_err(|e| {
        io::Error::new(e.kind(), format!("reading {path}: {e}"))
    })
}

fn main() {
    match read_config("config.toml") {
        Ok(s) => println!("Config loaded: {} bytes", s.len()),
        Err(e) => eprintln!("Config error: {e}"),
    }
}
