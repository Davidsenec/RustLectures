trait Area { fn area(&self) -> f32; }

#[derive(Debug)]
struct Circle { r: f32 }
#[derive(Debug)]
struct Rect { w: f32, h: f32 }

impl Area for Circle { fn area(&self) -> f32 { std::f32::consts::PI * self.r * self.r } }
impl Area for Rect   { fn area(&self) -> f32 { self.w * self.h } }

// Static dispatch: monomorphized for each T used (Circle, Rect)
fn total_area_static<T: Area>(shapes: &[T]) -> f32 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    let cs = [Circle { r: 2.0 }, Circle { r: 3.0 }];
    let rs = [Rect { w: 2.0, h: 5.0 }, Rect { w: 1.0, h: 1.0 }];
    println!("circles: {}", total_area_static(&cs)); // compiles a Circle-specialized version
    println!("rects:   {}", total_area_static(&rs)); // compiles a Rect-specialized version
}
