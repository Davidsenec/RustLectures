struct Bag(Vec<i32>);
impl Bag {
    fn into_vec(self) -> Vec<i32> { self.0 }   // consumes self
}
fn main() {
    let b = Bag(vec![1,2,3]);
    let v = b.into_vec();        // b is moved here
    b.push(4);                // ❌ error: value used after move
 }