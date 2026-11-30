use std::fs::{self, File}; 
use std::io::{BufRead, BufReader};

fn main() -> std::io::Result<()> {
    fs::File::create("test.txt")?;
    let file = File::open("test.txt")?;
    let reader = BufReader::new(file);
    
    fs::write("test.txt", "gay\ngay")?;

    for (index, line) in reader.lines().enumerate() {
        let line = line?;
        println!("Line {}: {}", index + 1, line);
    }


    Ok(())
}
