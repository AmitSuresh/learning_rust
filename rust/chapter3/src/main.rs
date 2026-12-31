use std::io;

fn main() {
    let x = 5;
    println!("value of x:{x}");
    let x = x + 1;
    println!("value of x:{x}");
    {
        let x = x * 2;
        println!("value of x:{x}")
    }
    println!("value of x:{x}");
    let sum = 5 + 10;
    let diff = 5 - 5;
    let mul = 5 * 5;
    let quot = 56.7 / 32.2;
    let trunc = -5 / 3;
    let rem = -5 % 3;
    println!("{sum},{diff},{mul},{quot},{trunc},{rem}");
    println!("Test22");
    let t = true;
    let f: bool = false;
    println!("{t},{f}");

    let c = 'z'; // ASCII char
    let z: char = 'ℤ'; // Unicode math symbol
    let heart_eyed_cat = '😻'; // Emoji
    println!("{}", heart_eyed_cat);
    let heart_eyed_cat = '\u{1F63B}';
    println!("{}, {}, {}", c, z, heart_eyed_cat);
    let mut spaces = " ";
    //spaces = spaces.len(); //This doesn't work
    println!("spaces->{}", spaces);
    let spaces = spaces.len();
    println!("spaces->{}", spaces);
    //let guess = "42".parse().expect("not a number!"); // This doesn't work either
    let guess: u32 = "42".parse().expect("not a number!");

    let tup: (i32, f64, u8) = (-400, 500.0, 2);
    let tup = (44, -44, 2.2);
    let (x, y, z) = tup;
    println!("{}", y);
    println!("{}", tup.1);

    let arr = [1, 2, 3, 4, 5];
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let a: [i32; 5] = [1, 2, 3, 4, 5];
    let five_threes = [3; 5];

    println!("{}", a[4]);
    println!("{}", five_threes[3]);

    println!("Please enter an index to find from the array");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read the line");
    let index: usize = index.trim().parse().expect("Input was not a number!");
    let element = a[index];
    println!("index{index}: {element}");

    //Functions
    another_function(7);
    print_height("Amit", 174, "cm");
    println!("{}", test_fn("waste", 3).to_string());
    //Statements and Expressions
}
fn another_function(x: i32) {
    println!("printing from the function {x}");
}
fn print_height(name: &str, value: u32, label: &str) {
    println!("{name} is {value}{label} tall.");
}
fn test_fn(some: &str, another: i32) -> i32 {
    println!("useless: {}", some);
    another
}
