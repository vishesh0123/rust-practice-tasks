// Task: Custom Error Types with Detailed Variants
//
// This task demonstrates:
// - Creating custom error enums with structured data
// - Implementing Display trait for custom errors
// - Using enum variants with associated fields for rich error information
// - Validation logic that returns specific error types
// - Pattern matching on custom error variants
//
// Key Learning: Custom error types let you capture context-specific information about what went wrong.
// By implementing Display, you can provide user-friendly error messages while keeping detailed data in the error type.

use std::fmt::Display;

fn main() {
    let username = "john_doe123";
    println!(
        "Validate username {} = {:?}",
        username,
        validate_username(username)
    );
    let username = "";
    println!(
        "Validate username {} = {:?}",
        username,
        validate_username(username)
    );
    let username = "ab";
    println!(
        "Validate username {} = {:?}",
        username,
        validate_username(username)
    );
    let username = "this_is_way_too_long_username";
    println!(
        "Validate username {} = {:?}",
        username,
        validate_username(username)
    );
    let username = "bad-char";
    println!(
        "Validate username {} = {:?}",
        username,
        validate_username(username)
    );
}

#[derive(Debug)]
enum ValidationError {
    TooShort { min_length: usize, actual: usize },
    TooLong { max_length: usize, actual: usize },
    InvalidCharacter { ch: char, position: usize },
    Empty,
}

impl Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooShort { min_length, actual } => {
                write!(f, "TooShort. Min length {}, actual {}", min_length, actual)
            }
            Self::TooLong { max_length, actual } => {
                write!(f, "TooLong. Max length {}, actual {}", max_length, actual)
            }
            Self::InvalidCharacter { ch, position } => {
                write!(
                    f,
                    "InvalidCharacter. Character '{}', position {}",
                    ch, position
                )
            }
            Self::Empty => {
                write!(f, "Empty")
            }
        }
    }
}

fn validate_username(username: &str) -> Result<String, ValidationError> {
    if username.is_empty() {
        return Err(ValidationError::Empty);
    }
    let len = username.len();
    if len < 3 {
        return Err(ValidationError::TooShort {
            min_length: 3,
            actual: len,
        });
    } else if len > 15 {
        return Err(ValidationError::TooLong {
            max_length: 15,
            actual: len,
        });
    } else {
        let f = username
            .chars()
            .position(|char| !is_char_alphanumeric(char));
        if f.is_some() {
            let c = username.chars().nth(f.unwrap());
            return Err(ValidationError::InvalidCharacter {
                ch: c.unwrap(),
                position: f.unwrap(),
            });
        }
        Ok(username.to_string())
    }
}

fn is_char_alphanumeric(char: char) -> bool {
    if char >= 'a' && char <= 'z' {
        true
    } else if char >= 'A' && char <= 'Z' {
        true
    } else if char >= '0' && char <= '9' {
        true
    } else if char == '_' {
        true
    } else {
        false
    }
}
