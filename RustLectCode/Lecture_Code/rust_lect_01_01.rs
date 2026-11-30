fn main() {
    let arr = [5, 10, 15, 20, 25];
    let slice = &arr[1..4];  // start at index 1 and stop before index 4
    let info = ("Rust", 2024, true);
    for x in slice {
        println!("{}", x);
    };
    println!("{} {} {}", info.0, info.1, info.2);
}