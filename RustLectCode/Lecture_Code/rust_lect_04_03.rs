fn check_positive(num: i32) -> bool {
    if num <= 0 {
        return false;
    }
    true
}

fn main() {
    println!("{}", check_positive(10));
}