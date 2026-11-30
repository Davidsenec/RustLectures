fn modify_by_value(mut x: i32) {
    x += 10;
    println!("Inside function: {}", x);
}
fn modify_by_reference(x: &mut i32) {   // x contains the address of a,  &x is the address x
    *x += 10;
    println!("Inside function: {} {} {} {:p}", *x, x, &x, x as *const i32);
}

fn main() {
    let mut a = 20;
    modify_by_value(a);
    println!("In main: {}", a);
    modify_by_reference(&mut a);
    println!("In main: {}", a);    

}
