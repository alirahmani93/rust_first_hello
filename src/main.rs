// fn add(a: i32,b: i32)-> i32 { a+b }

fn is_prime(_number: u32) -> bool {
    if _number < 2 { return false; }

    for i in 2..=((_number as f64).sqrt() as u32) {
        //      print!("{}\n" ,i);
        if _number % i == 0 { return false; }
    }
    return true;
}


/// Outer Doc string

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}


fn divide(dividend: f64, divisor: f64) -> Option<f64> {
    //! Inner Doc string

    if divisor == 0.0 {
        None
    } else {
        Some(dividend / divisor)
    }
}

fn get_number() -> Result<i32, std::num::ParseIntError> {
    let s = "123";
    let num: i32 = s.parse()?;
    Ok(num)
}

fn main() {
    // panic!("Something went terribly wrong!");

    match divide(10.0, 2.0) {
        Some(result) => println!("Result: {}", result),
        None => println!("Cannot divide by zero!"),
    }

    match get_number() {
        Ok(n) => println!("Number: {}", n),
        Err(e) => println!("Error: {}", e),
    }

    let string1 = String::from("long string");
    let result;

    let string2 = String::from("short");
    result = longest(string1.as_str(), string2.as_str());

    println!("{}", result);

    let mut s = String::from("hello");
    let r1 = &s;
    println!("{}", r1);
    let r2 = &mut s;
    println!("{}", r2);
    println!("{}, {}", r1, r2);


    for i in 1..=20 {
        if i % 15 == 0 { println!("FizzBuzz {}", i) } else if i % 3 == 0 { println!("Fizz {}", i) } else if i % 5 == 0 { println!("Buzz {}", i) }

        match (i % 3, i % 5) {
            (0, 0) => println!("FizzBuzz"),
            (0, _) => println!("Fizz"),
            (_, 0) => println!("Buzz"),
            _ => println!("{}", i)
        }
    }


    for n in 0..15 {
        println!("{} is prime? {}", n, is_prime(n));
    }

    let arr = [1, 2, 3];
    for val in arr.iter() {
        println!("{}", val);
    }

    for ref mut i in 0..3 {
        print!("{}\n", i);
        *i += 1;
    }


    for i in 0..3 {        // 0..3 is a Range: 0,1,2
        println!("{}", i);
    }

    let mut n: i32 = 0;
    while n < 4 {
        println!("n is {}", n);
        n += 1;
    }


    let result = loop {
        break 42;
    };
    println!("{}", result)


    let mut count = 0;
    loop {
        count += 1;
        if count == 3 {
            break;
        }
        println!("count={}", count)
    }


    let n = 11;
    let parity = if n % 2 == 0 { "even" } else { "Odd" };
    println!("parity is {}", parity);


    let x = 5;
    println!("Hello, world!");
    let mut y = 5;
    y = 6;
    let s = "hello";
    let s2 = String::from("owned string");
    println!("{}-- {}", s, s2);
    let z = 1;
    println!(z);
    let z = z + 1;
    println!(z);

    println!("all: {}, {}, {}", x, y, z);

    let sum_num = add(10, 20);
    println!("10+20 equal {}", sum_num);


    let x = 040;
    match x {
        1 => println!("one"),
        2 | 3 => println!("two or three"),
        4..=10 => println!("four to ten"),
        _ => println!("else")
    }
}

