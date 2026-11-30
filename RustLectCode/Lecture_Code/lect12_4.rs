fn main() {
    let input = 'x';
    match input {
        'q' => println!("Quitting"),
        'a' | 's' | 'w' | 'd' => println!("Moving around"),
        '0'..='9' => println!("Number input"),
        key if key.is_lowercase() => println!("Lowercase: {key}"),
        _ => println!("Something else"),
    }

    let expected = 5;
    match 123 { 
        expected => println!("This ALWAYS matches (new binding named 'expected') - {expected}"),
        _ => println!("Something else"),
    }

    const EXPECTED: i32 = 5;
    match 123 { 
        EXPECTED => println!("Matches only if value is 5"),
        _ => println!("Not 5"),
    }
}
