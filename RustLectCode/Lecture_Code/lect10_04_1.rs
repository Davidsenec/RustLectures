use std::fs::File;

fn main() {
    let r = File::open("data.txt");           // Result<File, io::Error>
    match r {
        Ok(f) => println!("Opened file: {:?}", f),
        Err(e) => eprintln!("Could not open file: {e}"),
    }
}
