fn return_first<T, U>(a: T, _b: U) -> T {
    a
}

fn swap<T>(a: &mut T, b: &mut T) {
    std::mem::swap(a, b);
}


fn main() {
./lect14_01
    let number = return_first(42, "hello");
    println!("The first value was: {}", number);

    // Here, T is a String and U is a bool.
    let text = return_first(String::from("world"), false);
    println!("The first value was: {}", text);

    // --- Using `swap` ---
    let mut x = 5;
    let mut y = 10;
    println!("Before swap: x = {}, y = {}", x, y);
    swap(&mut x, &mut y);
    println!("After swap: x = {}, y = {}", y, x);

    let mut name1 = String::from("Alice");
    let mut name2 = String::from("Bob");
    println!("Before swap: name1 = {}, name2 = {}", name1, name2);
    swap(&mut name1, &mut name2);
    println!("After swap: name1 = {}, name2 = {}", name2, name1);
}
