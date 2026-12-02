fn main() {
    // Integer types
    let a: i32 = 100;
    let b: u32 = 200;

    // Floating-point types
    let c: f32 = 3.14;
    let d: f64 = 99.99;

    // Boolean type
    let is_active: bool = true;

    // Character type
    let letter: char = 'R';

    // String types
    let text: &str = "Hello Rust";
    let message: String = String::from("Programming");

    println!("i32: {}", a);
    println!("u32: {}", b);
    println!("f32: {}", c);
    println!("f64: {}", d);
    println!("Boolean: {}", is_active);
    println!("Character: {}", letter);
    println!("String slice: {}", text);
    println!("String: {}", message);
}
