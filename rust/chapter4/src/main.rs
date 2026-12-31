fn main() {
    let s = "hello";
    println!("{}", s);

    let mut str = String::from("hello");
    str.push_str(", world!");
    println!("{str}");

    let str2 = str;
    //str is no longer valid
    //println!("we copied str2 {} from str {}", { str }, { str2 });
}
