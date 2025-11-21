// Task: Error Propagation with the ? Operator
//
// This task demonstrates:
// - Using the ? operator to propagate errors up the call stack
// - Returning Result types from main() function
// - Working with dyn std::error::Error trait objects
// - Chaining multiple fallible operations
// - Error conversion with the ? operator
//
// Key Learning: The ? operator is syntactic sugar for error propagation. When ? encounters
// an Err, it immediately returns that error from the current function, avoiding nested match expressions.

use std::{
    fs::File,
    io::{BufRead, BufReader},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let num = parse_number_from_file("number.txt")?;
    println!("Num is {}", num);
    Ok(())
}

fn read_first_line(filename: &str) -> Result<String, std::io::Error> {
    let file = File::open(filename)?;
    BufReader::new(file).lines().next().unwrap()
}
fn parse_number_from_file(filename: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let first_line = read_first_line(filename)?;
    Ok(first_line.parse::<i32>()?)
}
