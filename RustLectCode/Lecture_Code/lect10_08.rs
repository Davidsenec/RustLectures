use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Read, Write};

fn write_demo(path: &str) -> io::Result<()> {
    // Bring the Write trait into scope to use write_all
    let mut file = File::create(path)?;
    file.write_all("Hello\n".as_bytes())?;
    file.write_all(String::from("world!\n").as_bytes())?;
    Ok(())
}

fn read_demo(path: &str) -> io::Result<String> {
    // Bring the Read trait into scope to use read_to_string
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

fn copy_file(source: &str, destination: &str) -> io::Result<u64> {
    // Efficient buffered copy (4 KiB chunks)
    let mut file_in = File::open(source)?;
    let mut file_out = File::create(destination)?;
    let mut buffer = [0u8; 4096];
    let mut total: u64 = 0;

    loop {
        let nbytes = file_in.read(&mut buffer)?;
        if nbytes == 0 {
            // EOF reached
            break;
        }
        file_out.write_all(&buffer[..nbytes])?;
        total += nbytes as u64;
    }

    Ok(total)
}

fn main() -> Result<(), Box<dyn Error>> {
    let src = "data.txt";
    let dst = "data_copy.txt";

    // 1) Write to a file
    write_demo(src)?;
    println!("Wrote to {src}");

    // 2) Read from the file
    let contents = read_demo(src)?;
    print!("Read back from {src}:\n{contents}");

    // 3) Copy the file efficiently
    let copied = copy_file(src, dst)?;
    println!("Copied {copied} bytes from {src} → {dst}");

    // (Optional) show sizes to verify
    let size_src = fs::metadata(src)?.len();
    let size_dst = fs::metadata(dst)?.len();
    println!("Sizes: {src}={size_src} bytes, {dst}={size_dst} bytes");

    Ok(())
}
