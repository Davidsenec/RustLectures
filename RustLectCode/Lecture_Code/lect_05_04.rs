enum Season {
    Summer,
    Rainy,
    Winter,
}

// Implement methods for the Direction enum
impl Season {

    fn describe(&self) -> String {
        match self {
            Season::Summer => "Now is summer".to_string(),
            Season::Rainy => "Now is rainy".to_string(),
            Season::Winter => "Now is winter".to_string(),
        }
    }

    fn action(&self) {
        match self {
            Season::Summer => println!("Very hot"),
            Season::Rainy => println!("Raining all day"),
            Season::Winter => println!("Very cold"),
        }
    } 
}

 
fn describe_season(ss: &Season) {
    println!("{}", ss.describe());
} 

fn print_x(x : u32) {
    println!("{}", x);
}

fn main() {
    let x : u32 = 20;
    // Create instances of Direction
    let s = Season::Summer;
    let r = Season::Rainy;
    let w = Season::Winter;

    print_x(x);
    println!("{}", s.describe());
    println!("{}", r.describe());
    println!("{}", w.describe());
    describe_season(&s);
    s.action();
    r.action();
    w.action();
}
