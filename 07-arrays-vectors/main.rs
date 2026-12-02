fn main() {
    // Array
    let numbers = [10, 20, 30, 40, 50];

    println!("Array: {:?}", numbers);
    println!("First element: {}", numbers[0]);

    // Vector
    let mut fruits = vec![
        "Apple",
        "Banana",
        "Orange"
    ];

    // Add element
    fruits.push("Mango");

    // Remove last element
    fruits.pop();

    println!("Fruits: {:?}", fruits);

    // Loop through Vector
    for fruit in &fruits {
        println!("Fruit: {}", fruit);
    }

    // Vector length
    println!("Total fruits: {}", fruits.len());
}
