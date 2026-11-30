use std::ops::Add;

#[derive(Clone, Copy, Debug)]
struct Vec2 {
    x: f32,
    y: f32,
}

// Vec2 + Vec2
impl Add for Vec2 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

// Optional: Vec2 + f32 (drop this block if you don't need scalar add)
impl Add<f32> for Vec2 {
    type Output = Self;
    fn add(self, rhs: f32) -> Self::Output {
        Self { x: self.x + rhs, y: self.y + rhs }
    }
}

fn main() {
    let a = Vec2 { x: 1.0, y: 2.0 };         // no `new()`
    let b = Vec2 { x: 3.5, y: -0.5 };

    let c = a + b;                            // uses Add<Vec2>
    let d = c + 1.0;                          // uses Add<f32> (if kept)

    println!("a = {:?}", a);                  // Debug print, no Display needed
    println!("b = {:?}", b);
    println!("a + b = {:?}", c);
    println!("(a + b) + 1.0 = {:?}", d);
}
