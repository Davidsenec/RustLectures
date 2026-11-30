// 1) Contract: a trait that requires a length() method
trait Length {
    fn length(&self) -> f32;
}

// 2) A simple 2D vector type
#[derive(Debug)]
struct Vec2 {
    x: f32,
    y: f32,
}

// 3) Implementation: make Vec2 satisfy the Length contract
impl Length for Vec2 {
    fn length(&self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}


fn main() {
    let v = Vec2 { x: 3.0, y: 4.0 }; // 3-4-5 triangle → length = 5
    println!("v.length() = {}", v.length());
}