fn takes_tuple(tuple: (char, i32, bool, u8)) {
    // Bind all fields
    let (a, b, c, d) = tuple;
    println!("all: a={a}, b={b}, c={c}, d={d}");

    // Ignore the first field
    let (_, b2, c2, d2) = tuple;
    println!("ignore first: b2={b2}, c2={c2}, d2={d2}");

    // Keep only the ends with `..` eliding the middle
    let (first, .., last) = tuple;
    println!("ends: first={first}, last={last}");

    // `tuple` is still usable here because (char, i32, bool, u8) is Copy
    println!("tuple still accessible: {:?}", tuple);
}

fn takes_array(a: [u8; 5]) {
    // Destructure array: first and last, elide the middle
    let [first, .., last] = a;
    println!("array ends: first={first}, last={last}");
    println!("array length: {}", a.len()); // `a` still usable (Copy)
}

fn main() {
    let t = ('x', 42, true, 7u8);
    takes_tuple(t);

    let arr = [10u8, 20, 30, 40, 50];
    takes_array(arr);
}
