fn greet() {
    println!("Hello, Rust!");
}

fn greet_user(name: &str) {
    println!("Welcome, {}!", name);
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

fn is_even(number: i32) -> bool {
    number % 2 == 0
}

fn main() {
    greet();

    greet_user("Developer");

    let sum = add(10, 20);
    println!("Addition: {}", sum);

    let product = multiply(5, 4);
    println!("Multiplication: {}", product);

    println!("Is even: {}", is_even(10));
}
