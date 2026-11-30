use std::io;

fn touch(path: &str) -> io::Result<()> {
    std::fs::write(path, b"hello\n")?;
    Ok(())
}

fn main() -> io::Result<()> {
    touch("hello.txt")?;
    println!("created hello.txt");
    Ok(())
}
