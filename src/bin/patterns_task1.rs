// Task: Advanced Pattern Matching and Destructuring
//
// This task demonstrates:
// - Enum destructuring with named fields and tuple variants
// - Guard clauses (match guards) for conditional pattern matching
// - Range patterns (1..=100, a @ 100..=200) with binding
// - Wildcard patterns and ignore patterns (.., _, ...)
// - Nested destructuring in tuples and enums
// - Pattern matching in function parameters
// - Variable binding and shadowing in match expressions
// - The @ binding operator for capturing matched values
// - if let patterns and while let patterns
// - Composite patterns: matching tuples of enums
//
// Key Learning: Patterns are a fundamental Rust feature that enable safe destructuring of complex data structures. Pattern matching combines extraction, validation, and binding into a single expressive construct, reducing errors from manual field access.

fn main() {
    println!("=== Pattern Matching Mastery Demo ===\n");

    // 1. Testing parse_commands with various patterns
    println!("--- Testing Command Parsing ---");
    let commands = vec![
        Command::Quit,
        Command::Move { x: 10, y: 20 },
        Command::Write(String::from("Hello, patterns!")),
        Command::ChangeColor(Color::Rgb(255, 0, 0)), // Red - guard match
        Command::ChangeColor(Color::Rgb(150, 150, 150)), // @ binding match
        Command::ChangeColor(Color::Rgb(50, 100, 200)), // Strange color
        Command::ChangeColor(Color::Hsv(120, 100, 80)), // HSV format
    ];
    parse_commands(commands);

    // 2. Testing process_coordinates with let destructuring and for loop patterns
    println!("\n--- Testing Coordinate Processing ---");
    let coords = [(0, 0), (0, 5), (3, 0), (2, 99), (5, 7)];

    // Demonstrate let destructuring
    let (first_x, first_y) = coords[0];
    println!("First coordinate: ({}, {})", first_x, first_y);

    process_coordinates(&coords);

    // 3. Testing config_settings with tuple matching
    println!("\n--- Testing Config Settings ---");
    config_settings(Some(10), Some(20));
    config_settings(Some(10), None);
    config_settings(None, Some(20));
    config_settings(None, None);

    // 4. Testing filter_numbers with while let and ranges
    println!("\n--- Testing Number Filtering ---");
    let numbers = vec![5, 50, 101, 102, 103, 150, 500];
    filter_numbers(numbers);

    // 5. Demonstrate variable shadowing in match
    println!("\n--- Demonstrating Variable Shadowing ---");
    let x = Some(5);
    let y = 10;

    match x {
        Some(50) => println!("Got 50"),
        Some(y) => println!("Matched, y = {} (shadows outer y)", y),
        _ => println!("Default case, x = {:?}", x),
    }
    println!("Outside match: x = {:?}, y = {}", x, y);

    // 6. Function parameter destructuring
    println!("\n--- Testing Function Parameter Destructuring ---");
    fn print_tuple_point(&(x, y): &(i32, i32)) {
        println!("Point coordinates: ({}, {})", x, y);
    }

    let point = (100, 200);
    print_tuple_point(&point);

    // 7. Complex nested destructuring
    println!("\n--- Testing Nested Destructuring ---");
    let nested = ((1, 2), (3, 4));
    let ((a, b), (c, d)) = nested;
    println!("Nested tuple destructured: a={}, b={}, c={}, d={}", a, b, c, d);

    // 8. Ignoring patterns with _
    println!("\n--- Testing Ignore Patterns ---");
    let tuple = (1, 2, 3, 4, 5);
    let (first, _, third, ..) = tuple;
    println!("First: {}, Third: {} (ignored 2, 4, 5)", first, third);

    println!("\n=== Pattern Matching Demo Complete! ===");
}

enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(Color),
}

enum Color {
    Rgb(u8, u8, u8),
    Hsv(u8, u8, u8),
}

fn parse_commands(commands: Vec<Command>) {
    for i in commands {
        match i {
            Command::Quit => {
                println!("Quitting!!")
            }
            Command::Move { x, y } => {
                println!("Moved in ({},{})", x, y);
            }
            Command::Write(msg) => {
                println!("Writing {}", msg)
            }
            Command::ChangeColor(Color::Hsv(_, _, _)) => {
                println!("Color is in HSV format!!")
            }
            Command::ChangeColor(Color::Rgb(255, 0, 0)) => {
                println!("Red Color!!!");
            }
            Command::ChangeColor(Color::Rgb(a @ 100..=200, b @ 100..=200, c @ 100..=200)) => {
                println!("RGB values are in range 100 to 200");
            }
            _ => {
                println!("Strange Color")
            }
        }
    }
}

fn process_coordinates(coords: &[(i32, i32)]) {
    if let Some(_) = coords.first() {
        for &c in coords {
            match c {
                (0, 0) => println!("Center"),
                (0, _) => println!("On y axis"),
                (_, 0) => println!("On x axis"),
                (2, ..) => println!("X corordinate is 2"),
                _ => println!("Somewhere .."),
            }
        }
    }
}

fn config_settings(setting: Option<i32>, new_val: Option<i32>) {
    match (setting, new_val) {
        (Some(_), Some(_)) => println!("Both values are set , cant override"),
        _ => println!("Can set new value"),
    }
}

fn filter_numbers(nums: Vec<i32>) {
    let mut iter = nums.into_iter();
    while let Some(i) = iter.next() {
        match i {
            1..=100 => println!("In 1 to 100"),
            101 | 102 | 103 => println!(" in 101 to 103"),
            _ => println!(" _ "),
        }
    }
}
