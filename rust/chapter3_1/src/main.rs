fn main() {
    let condition = true;
    if condition {
        println!("true");
    }
    let condition: u32 = 5;
    if condition != 0 {
        println!("not 0");
    }
    let new_con = if condition < 10 { 1 } else { 20 };
    println!("{}", new_con.to_string());
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };
    println!("{}", result.to_string());
    let mut count = 0;
    'counting: loop {
        let mut remaining = 5;
        loop {
            if remaining == 3 {
                println!("Remaining: {remaining}");
                break;
            }
            if count == 2 {
                println!("count: {count}");
                break 'counting;
            }
            println!("reducing");
            remaining -= 1;
        }

        count += 1;
        println!("increasing count: {count}");
    }

    println!("End count={count}");

    let mut num = 3;

    while num != 0 {
        println!("num:{num}");
        num -= 1;
    }
    println!("lift off!");

    let a = [1, 2, 3, 4, 5];

    let mut index = 0;

    while index < a.len() {
        println!("index: {}", a[index]);
        index += 1;
    }

    for element in a {
        println!("element: {element}")
    }

    for num in (1..=4).rev() {
        println!("num: {}", num);
    }
    println!("Farenheit to Celsius: 100 degrees = {}", f_to_c(100.0));
    println!("Celsius to Farenheit: 36 degrees = {}", c_to_f(36.7));

    for n in 0..=11 {
        println!("fibo: {}", gen_fibonacci(n));
    }
}

fn f_to_c(f: f64) -> f64 {
    (f - 32.0) / 1.8
}

fn c_to_f(c: f64) -> f64 {
    c * 1.8 + 32.0
}

fn gen_fibonacci(i: u32) -> u32 {
    let mut previous = 0;
    let mut current = 1;

    if i == 0 {
        return 0;
    }

    for _ in 2..=i {
        let next = previous + current;
        previous = current;
        current = next;
    }
    current
}
