fn main() {
    let score = 85;

    if score >= 80 {
        println!("Grade: A");
    } else if score >= 70 {
        println!("Grade: B");
    } else if score >= 60 {
        println!("Grade: C");
    } else if score >= 50 {
        println!("Grade: D");
    } else {
        println!("Grade: F");
    }

    // Match expression
    let number = 2;

    match number {
        1 => println!("One"),
        2 => println!("Two"),
        3 => println!("Three"),
        _ => println!("Unknown number"),
    }
}
