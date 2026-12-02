use std::fs;
use std::num::ParseIntError;

// Result: Handle success and errors
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err(String::from("Cannot divide by zero"));
    }

    Ok(a / b)
}

// Option: Handle optional values
fn find_number(numbers: &[i32], target: i32) -> Option<usize> {
    numbers.iter().position(|&number| number == target)
}

// Parse string into integer
fn parse_number(text: &str) -> Result<i32, ParseIntError> {
    text.parse::<i32>()
}

fn main() {
    // Result
    match divide(10.0, 2.0) {
        Ok(result) => println!("Division: {}", result),
        Err(error) => println!("Error: {}", error),
    }

    // Error example
    match divide(10.0, 0.0) {
        Ok(result) => println!("Division: {}", result),
        Err(error) => println!("Error: {}", error),
    }

    // Option
    let numbers = [10, 20, 30, 40];

    match find_number(&numbers, 30) {
        Some(index) => println!("Found at index: {}", index),
        None => println!("Number not found"),
    }

    // Parse error handling
    match parse_number("123") {
        Ok(number) => println!("Parsed number: {}", number),
        Err(error) => println!("Parse error: {}", error),
    }

    // File error handling
    match fs::read_to_string("example.txt") {
        Ok(content) => println!("File content: {}", content),
        Err(error) => println!("File error: {}", error),
    }
}
