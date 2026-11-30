trait Area { fn area(&self) -> f32; }

struct Circle { r: f32 }
struct Rect { w: f32, h: f32 }

impl Area for Circle { fn area(&self) -> f32 { std::f32::consts::PI * self.r * self.r } }
impl Area for Rect   { fn area(&self) -> f32 { self.w * self.h } }

// Dynamic dispatch: one function works for any &dyn Area
fn total_area_dyn(shapes: &[&dyn Area]) -> f32 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    let c = Circle { r: 2.0 };
    let r = Rect { w: 2.0, h: 5.0 };
    let items: [&dyn Area; 2] = [&c, &r]; // mix types
    println!("mixed: {}", total_area_dyn(&items));
}
