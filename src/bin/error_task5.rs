// Task: Custom Error Types with From Trait for Error Conversion
//
// This task demonstrates:
// - Creating custom error enums that wrap multiple error types
// - Implementing the From trait for automatic error conversion
// - Using the ? operator with custom error types
// - Combining I/O errors, parsing errors, and validation errors
// - Providing a unified error interface through the Display trait
//
// Key Learning: By implementing From<E> for your custom error type, you enable automatic
// conversion of underlying errors with the ? operator, making error handling cleaner and more composable.

use std::{fmt::Display, fs::File, io::Read, num::ParseIntError};

fn main() -> Result<(), FileProcessError> {
    let average = calculate_average("number.txt")?;
    println!("average : {}", average);
    Ok(())
}

#[derive(Debug)]
enum FileProcessError {
    IoError(std::io::Error),
    ParseError(std::num::ParseIntError),
    ValidationError(String),
}

impl From<std::io::Error> for FileProcessError {
    fn from(value: std::io::Error) -> Self {
        Self::IoError(value)
    }
}

impl From<ParseIntError> for FileProcessError {
    fn from(value: ParseIntError) -> Self {
        Self::ParseError(value)
    }
}

impl Display for FileProcessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FileProcessError::IoError(e) => write!(f, "I/O Error: {}", e),
            FileProcessError::ParseError(e) => write!(f, "Parse Error: {}", e),
            FileProcessError::ValidationError(msg) => write!(f, "Validation Error: {}", msg),
        }
    }
}
fn read_and_parse_numbers(filename: &str) -> Result<Vec<i32>, FileProcessError> {
    let mut file = File::open(filename)?;
    let mut buffer = String::new();
    file.read_to_string(&mut buffer)?;
    let mut vec = Vec::<i32>::new();
    for i in buffer.lines() {
        let num = i.parse::<i32>()?;
        if num.is_negative() {
            return Err(FileProcessError::ValidationError(
                "Number is negative".to_string(),
            ));
        }
        vec.push(num);
    }
    Ok(vec)
}
fn calculate_average(filename: &str) -> Result<f64, FileProcessError> {
    let vec = read_and_parse_numbers(filename)?;
    if vec.is_empty() {
        return Err(FileProcessError::ValidationError(
            "No numbers toi average".to_string(),
        ));
    }
    let mut sum = 0;
    for i in vec.iter() {
        sum += *i;
    }
    Ok(sum as f64 / vec.len() as f64)
}
