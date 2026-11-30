// 1) Define our own trait (the "extension" API).
trait HasLength {
    fn length(&self) -> usize;
}

// 2) Implement our trait for external types (allowed by the orphan rule).
impl HasLength for str {
    fn length(&self) -> usize {
        // Count Unicode scalar values (not bytes).
        self.chars().count()
    }
}

impl HasLength for String {
    fn length(&self) -> usize {
        // Reuse the `str` impl.
        self.as_str().chars().count()
        // or: <str as HasLength>::length(self.as_str())
    }
}

fn main() {
    // Simple ASCII
    let a: &str = "hello";      // bytes: 5, chars: 5
    println!("a: bytes={}, chars={}", a.len(), a.length());

    // Multi-byte code point (é as one code point U+00E9)
    let b = "été";              // bytes: 5, chars: 3
    println!("b: bytes={}, chars={}", b.len(), b.length());

    // Combining mark example: e + ◌́ (U+0065 U+0301)
    let c = "e\u{0301}";        // visually "é"
    println!("c: bytes={}, chars={}", c.len(), c.length());

    // Works for String too
    let mut s = String::from("Rust");
    println!("s: bytes={}, chars={}", s.len(), s.length());
    s.push('🦀');               // crab emoji (4 bytes, 1 char)
    println!("s+🦀: bytes={}, chars={}", s.len(), s.length());
}
