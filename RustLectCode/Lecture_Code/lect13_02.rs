trait QuarticRoot {
    fn quartic_root(self) -> Self;
}

impl QuarticRoot for f32 {
    fn quartic_root(self) -> f32 {
        self.sqrt().sqrt()
    }
}

impl QuarticRoot for f64 {
    fn quartic_root(self) -> f64 {
        self.sqrt().sqrt()
    }
}

fn quartic_root<T: QuarticRoot>(x: T) -> T {
    // It calls the trait method on the value `x`.
    x.quartic_root()
}

fn main() {
    // Method-style
    println!("{}", 100f64.quartic_root());
    println!("{}", 100f32.quartic_root());
    // Function-style
    println!("{}", quartic_root(100f64));
    println!("{}", quartic_root(100f32));
} 