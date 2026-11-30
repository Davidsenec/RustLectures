fn main() {
    let factor = 3;  //  environment
    let multiply = |x| x * factor;  // captures `factor`			  // x is parameter
    println!("6 * {} = {}", factor, multiply(6));
}
