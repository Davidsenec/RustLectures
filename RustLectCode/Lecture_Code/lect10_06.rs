use std::io::{self, Write};

fn main() -> io::Result<()> {
    // ---- Low-level control (bytes API) ----
    {
        // Lock stdout once (more efficient for multiple writes)
        let mut out = io::stdout().lock();

        // `write` returns how many bytes were written (may be partial)
        out.write(b"Hello ")?; // byte string literal -> &[u8]

        let world = String::from("world");
        out.write(world.as_bytes())?; // String -> &[u8]

        // Ensure the entire buffer is written (no partials)
        out.write_all(b" (via write_all)\n")?; // adds newline
        // `write_all` returns Ok(()) or an error; never partial
    } // lock released here

    // ---- print!/println! (string formatting macros) ----
    print!("print! without newline... ");
    io::stdout().flush()?; // ensure prompt appears immediately

    println!("then println! adds a newline");

    // You can still format and write using the low-level path:
    {
        let mut out = io::stdout().lock();
        let n = 42;
        let line = format!("formatted via write_all: n = {n}\n");
        out.write_all(line.as_bytes())?;
    }

    Ok(())
}
