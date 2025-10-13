struct Fibonacci {
    current: u64,  
    next: u64,       
}

impl Fibonacci {
    fn new() -> Fibonacci {
        Fibonacci { current: 0, next: 1 }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<Self::Item> {
        let temp = self.current;
        self.current = self.next;
        self.next += temp;
        Some(temp)
    }

}

fn main() {
    let fib = Fibonacci::new();
    for (i, val) in fib.take(10).enumerate() {
        println!("Fibonacci {}: {}", i + 1, val);
    }
}