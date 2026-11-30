fn main() {
    let maybe: Option<i32> = Some(50);

    // ❌ This would NOT compile (refutable pattern in `let`), so it's commented out:
    // let Some(x) = maybe; // error[E0005]: refutable pattern in local binding

    // ✅ Use `if let` when you only care about the Some-case
    if Some(x) = maybe {
        println!("if let: x = {x}");
    } else {
        println!("if let: got None");
    }

    // ✅ Equivalent with `match` (exhaustive)
    match maybe {
        Some(x) => println!("match: x = {x}"),
        None => println!("match: got None"),
    }

    // ✅ `let-else` (Rust 1.65+): bind or early-exit the scope
    let maybe2: Option<&str> = Some("hello");
    let Some(s) = maybe2 else {
        println!("let-else: got None, stop here");
        return; // early exit if None
    };
    println!("let-else: s = {s}");
}
