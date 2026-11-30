fn calculate_area_and_perimeter(width: u32, height: u32) -> (u32, u32) {
    let area = width * height;
    let perimeter = 2 * (width + height);
    (area, perimeter) // return as a tuple
}

fn main() {
    let (area, perimeter) = calculate_area_and_perimeter(10, 5);
    println!("Area: {}", area);
    println!("Perimeter: {}", perimeter);
}
