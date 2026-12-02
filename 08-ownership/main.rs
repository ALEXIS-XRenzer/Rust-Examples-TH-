fn main() {
    // Ownership
    let name = String::from("Rust Programming");

    let new_name = name;

    println!("New name: {}", new_name);

    // Borrowing
    let language = String::from("Rust");

    print_language(&language);

    println!("Original value: {}", language);

    // Mutable Borrowing
    let mut message = String::from("Hello");

    update_message(&mut message);

    println!("Updated message: {}", message);

    // Clone
    let original = String::from("Hello Rust");

    let copied = original.clone();

    println!("Original: {}", original);
    println!("Copied: {}", copied);
}

fn print_language(text: &String) {
    println!("Language: {}", text);
}

fn update_message(text: &mut String) {
    text.push_str(", World!");
}
