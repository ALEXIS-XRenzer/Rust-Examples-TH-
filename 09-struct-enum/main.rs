struct User {
    name: String,
    age: u32,
    email: String,
}

enum Status {
    Online,
    Offline,
    Busy,
}

fn display_user(user: &User) {
    println!("Name: {}", user.name);
    println!("Age: {}", user.age);
    println!("Email: {}", user.email);
}

fn main() {
    // Create Struct
    let user = User {
        name: String::from("Developer"),
        age: 20,
        email: String::from("dev@example.com"),
    };

    display_user(&user);

    // Create Enum
    let status = Status::Online;

    match status {
        Status::Online => println!("Status: Online"),
        Status::Offline => println!("Status: Offline"),
        Status::Busy => println!("Status: Busy"),
    }
}
