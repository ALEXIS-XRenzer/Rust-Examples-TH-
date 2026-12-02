fn main() {
    // Loop
    let mut count = 1;

    loop {
        println!("Loop: {}", count);
        count += 1;

        if count > 3 {
            break;
        }
    }

    // While loop
    let mut number = 1;

    while number <= 5 {
        println!("While: {}", number);
        number += 1;
    }

    // For loop
    for i in 1..=5 {
        println!("For: {}", i);
    }

    // Continue
    for i in 1..=5 {
        if i == 3 {
            continue;
        }

        println!("Number: {}", i);
    }
}
