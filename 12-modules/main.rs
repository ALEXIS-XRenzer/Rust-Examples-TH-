mod user {
    pub fn greet() {
        println!("Hello from User Module!");
    }

    pub fn display_name(name: &str) {
        println!("User: {}", name);
    }

    pub mod account {
        pub fn login() {
            println!("Login successful!");
        }

        pub fn logout() {
            println!("Logout successful!");
        }
    }
}

mod calculator {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn subtract(a: i32, b: i32) -> i32 {
        a - b
    }
}

fn main() {
    // User Module
    user::greet();
    user::display_name("Developer");

    // Nested Module
    user::account::login();
    user::account::logout();

    // Calculator Module
    let sum = calculator::add(10, 20);
    let difference = calculator::subtract(20, 5);

    println!("Addition: {}", sum);
    println!("Subtraction: {}", difference);
}
