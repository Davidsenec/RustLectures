fn main() {
    let v = vec![1, 2, 3, 4];

    let vi:Vec<i32> = v.iter().map(|x| (x + 1)).filter(|x| *x < 5).collect();
    // let vb = v.into_iter();

    println!("{:?}", vi);
    // println!("{:?}", vb);
}
