use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");
    let secret_number = rand::thread_rng().gen_range(1..=10);
    //println!("The secret number is: {secret_number}");
    loop {
        println!("Please input your guess:");
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        //let guess: u32 = guess.trim().parse().expect("Please enter a valid number");
        println!("You guessed: {guess}");
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }

    let circle = Circle::new(5.0);
    println!("Area: {:.2}", circle.area());

    let radius = circle.into_radius();
    println!("Radius: {:.2}", radius);
}
struct Circle {
    radius: f64,
}

impl Circle {
    // Constructor: Creates a new Circle
    fn new(radius: f64) -> Self {
        Self { radius } // `Self` refers to the Circle type
    }

    // Method: Calculates the area
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius // Using `self` for instance fields
    }

    // Consumes the Circle and returns its radius
    fn into_radius(self) -> f64 {
        self.radius // Ownership of `self` is taken
    }
}
