use std::collections::HashMap;

fn main() {
    // Create HashMap
    let mut users: HashMap<String, String> = HashMap::new();

    // Insert data
    users.insert(
        String::from("name"),
        String::from("Developer"),
    );

    users.insert(
        String::from("language"),
        String::from("Rust"),
    );

    users.insert(
        String::from("country"),
        String::from("Thailand"),
    );

    // Access values
    if let Some(name) = users.get("name") {
        println!("Name: {}", name);
    }

    // Update value
    users.insert(
        String::from("language"),
        String::from("Rust Programming"),
    );

    // Remove data
    users.remove("country");

    // Check key
    println!("Has name: {}", users.contains_key("name"));

    // Loop through HashMap
    for (key, value) in &users {
        println!("{}: {}", key, value);
    }

    // Total entries
    println!("Total entries: {}", users.len());
}
