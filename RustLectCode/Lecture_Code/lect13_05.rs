// ---------- Part 1: One trait with multiple methods ----------
trait HasSqrtAndAbs {
    fn sqrt(self) -> Self;
    fn abs(self) -> Self;
}

// Implement for f32
impl HasSqrtAndAbs for f32 {
    fn sqrt(self) -> Self { f32::sqrt(self) }
    fn abs(self)  -> Self { f32::abs(self) }
}

// Implement for f64
impl HasSqrtAndAbs for f64 {
    fn sqrt(self) -> Self { f64::sqrt(self) }
    fn abs(self)  -> Self { f64::abs(self) }
}

// Implement for u32 (simple integer version)
// - abs: u32 is already non-negative → return self
// - sqrt: cast to f64 to compute, then cast back (truncates fractional part)
impl HasSqrtAndAbs for u32 {
    fn sqrt(self) -> Self { (self as f64).sqrt() as u32 }
    fn abs(self)  -> Self { self }
}

// ---------- Part 2: Two small traits + multiple bounds ----------
trait HasSquareRoot {
    fn sqrt(self) -> Self;
}

trait HasAbsoluteValue {
    fn abs(self) -> Self;
}

// Implement for f32 and f64 (the common numeric demo types)
impl HasSquareRoot for f32 { fn sqrt(self) -> Self { f32::sqrt(self) } }
impl HasSquareRoot for f64 { fn sqrt(self) -> Self { f64::sqrt(self) } }

impl HasAbsoluteValue for f32 { fn abs(self) -> Self { f32::abs(self) } }
impl HasAbsoluteValue for f64 { fn abs(self) -> Self { f64::abs(self) } }

// A generic function that needs BOTH sqrt() and abs()
fn abs_quartic_root<Number>(x: Number) -> Number
where
    Number: HasSquareRoot + HasAbsoluteValue,
{
    // |x|^(1/4) = sqrt(sqrt(|x|))
    x.abs().sqrt().sqrt()
}

// ---------- Demo ----------
fn main() {
    // Using the "one trait with two methods" style
    let a32: f32 = -16.0;
    // Method-dispatch will use inherent methods first; to force our trait’s method
    // we can use UFCS (fully qualified syntax):
    let a32_abs_via_trait = <f32 as HasSqrtAndAbs>::abs(a32);
    let a32_sqrt_via_trait = <f32 as HasSqrtAndAbs>::sqrt(a32_abs_via_trait);
    println!("(Part1) f32: abs then sqrt = {}", a32_sqrt_via_trait); // 4

    let n: u32 = 49;
    let n_sqrt = <u32 as HasSqrtAndAbs>::sqrt(n);
    println!("(Part1) u32: sqrt(49) = {}", n_sqrt); // 7 (integer truncation)

    // Using the "two traits + multiple bounds" style
    let x32: f32 = -100.0;
    let x64: f64 = -100.0;
    println!("(Part2) abs_quartic_root(f32 -100) = {}", abs_quartic_root(x32));
    println!("(Part2) abs_quartic_root(f64 -100) = {}", abs_quartic_root(x64));
}
