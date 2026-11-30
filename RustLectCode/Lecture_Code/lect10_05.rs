// Full demo: chaining Result with `?` in expanded and condensed styles.

fn f1(x: i32) -> Result<i32, String> {
    // Always succeeds: add 1
    Ok(x + 1)
}

fn f2(x: i32) -> Result<i32, String> {
    // Fails if the input is even, succeeds if odd.
    if x % 2 == 0 {
        Err("f2: even not allowed".to_string())
    } else {
        Ok(x * 2)
    }
}

fn f3(x: i32) -> Result<i32, String> {
    // Always succeeds: subtract 3
    Ok(x - 3)
}

fn f4(x: i32) -> Result<i32, String> {
    // Always succeeds: square it
    Ok(x * x)
}

// Expanded, step-by-step version (already correct)
fn f_expanded(x: i32) -> Result<i32, String> {
    let result1 = f1(x)?;      // may return early Err
    let result2 = f2(result1)?; // may return early Err
    let result3 = f3(result2)?; // may return early Err
    f4(result3)                // returns Result<i32, String>
}

// Condensed version A: return f4's Result directly (no final `?`)
fn f_condensed_a(x: i32) -> Result<i32, String> {
    f4(f3(f2(f1(x)?)?)?)
}

// Condensed version B: unwrap fully with `?` then wrap in Ok(...)
fn f_condensed_b(x: i32) -> Result<i32, String> {
    Ok(f4(f3(f2(f1(x)?)?)?)?)
}

// Helper to print a Result nicely
fn show(label: &str, x: i32, r: Result<i32, String>) {
    match r {
        Ok(v) => println!("{label}(x={x}) -> Ok({v})"),
        Err(e) => println!("{label}(x={x}) -> Err({e})"),
    }
}

fn main() {
    // Try a few inputs to show success vs. error propagation.
    // Note: f2 errors on even inputs; since f1 adds 1 first, the parity flips.
    // - x = 10 -> f1(10)=11 (odd) => f2 succeeds => whole chain succeeds.
    // - x = 9  -> f1(9)=10 (even) => f2 errors => early return with Err.
    // - x = 12 -> f1(12)=13 (odd) => f2 ok => success again.
    let inputs = [9, 10, 12];

    for &x in &inputs {
        show("f_expanded   ", x, f_expanded(x));
        show("f_condensed_a", x, f_condensed_a(x));
        show("f_condensed_b", x, f_condensed_b(x));
        println!("---");
    }
}
