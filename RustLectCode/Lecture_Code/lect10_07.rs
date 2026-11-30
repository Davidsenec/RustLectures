use std::error::Error;
use std::fmt;
use std::net::IpAddr;
use std::str::FromStr;

// ---- Custom type to demonstrate Display (value -> string) and FromStr (string -> value)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Point {
    x: i32,
    y: i32,
}

// Value -> String via Display
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// String -> Value via FromStr; accepts "x,y" with optional spaces
impl FromStr for Point {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<_> = s.split(',').map(|p| p.trim()).collect();
        if parts.len() != 2 {
            return Err(format!("expected 'x,y', got '{s}'"));
        }
        let x: i32 = parts[0].parse().map_err(|e| format!("x parse error: {e}"))?;
        let y: i32 = parts[1].parse().map_err(|e| format!("y parse error: {e}"))?;
        Ok(Point { x, y })
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    // ----------------------------
    // Values → String
    // ----------------------------
    let n = 42;
    let pi = 3.14159_f64;
    let ok = true;
    let ch = 'A';

    // Quick conversions
    let s_n = n.to_string();
    let s_pi = pi.to_string();
    let s_ok = ok.to_string();
    let s_ch = ch.to_string();

    // Formatted string
    let formatted = format!("n = {}, pi ≈ {:.2}, ok = {}, ch = {}", n, pi, ok, ch);

    // Join a list of numbers into one string: "1,2,3,4"
    let nums = vec![1, 2, 3, 4];
    let joined = nums.iter().map(i32::to_string).collect::<Vec<_>>().join(",");

    // Custom type -> String via Display
    let p = Point { x: 10, y: 20 };
    let p_str = p.to_string();

    println!("Values → String");
    println!("  s_n = {s_n}");
    println!("  s_pi = {s_pi}");
    println!("  s_ok = {s_ok}");
    println!("  s_ch = {s_ch}");
    println!("  formatted = {formatted}");
    println!("  joined = {joined}");
    println!("  Point Display: {p_str}");
    println!();

    // ----------------------------
    // String/&str → Values
    // ----------------------------
    // Basic primitives
    let x: i32 = "123".parse()?;                    // Ok(123)
    let y: f64 = "2.5".parse()?;                    // Ok(2.5)
    let b: bool = "true".parse()?;                  // "true"/"false" (lowercase)
    let trimmed: i32 = "   7  ".trim().parse()?;    // trim before parse

    // Non-decimal
    let hex: i32 = i32::from_str_radix("ff", 16)?;  // 255

    // Rich std types
    let ip: IpAddr = "192.168.1.10".parse()?;       // IpAddr::V4

    // Custom type via FromStr
    let p2: Point = "30, 40".parse()?;              // uses our impl

    println!("String → Values");
    println!("  x (i32) = {x}");
    println!("  y (f64) = {y}");
    println!("  b (bool) = {b}");
    println!("  trimmed (i32) = {trimmed}");
    println!("  hex ff (i32) = {hex}");
    println!("  ip (IpAddr) = {ip}");
    println!("  Parsed Point: {p2}");
    println!();

    // Example of handling an error explicitly (no `?`)
    match "12x".parse::<i32>() {
        Ok(v) => println!("Parsed 12x as {v} (unexpected)"),
        Err(e) => println!("Error parsing '12x' as i32: {e}"),
    }

    Ok(())
}
