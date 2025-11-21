// Task: String Slices, Lifetime Annotations, and Text Extraction
//
// This task demonstrates:
// - Working with string slices and immutable borrowing
// - Explicit lifetime annotations (&'a str) in function signatures
// - Extracting substrings between delimiters using find() and rfind()
// - Splitting strings and collecting results into vectors
// - Preserving string references across function calls
// - The relationship between string slices and function return values
//
// Key Learning: Lifetime annotations ensure that string slice references remain valid for as long as they're needed, preventing use-after-free errors and allowing safe sharing of borrowed data.

use std::ops::Add;

fn main() {
    let t1 = "hello world";
    let t2 = "Hello \"world\" here";
    let t3 = "i am the best \n programmer in \n my region";
    let q1 = extract_quoted_text(t1);
    let q2 = extract_quoted_text(t2);
    let lines = get_lines(t3);
    println!("Extracted quoted text from t1: {:?}", q1);
    println!("Extracted quoted text from t2: {:?}", q2);
    println!("Lines in t3: {:?}", lines);
}
fn extract_quoted_text<'a>(input: &'a str) -> Option<&'a str> {
    let first_quote_index = input.find('"');
    let last_quote_index = input.rfind('"');
    if first_quote_index.is_none() {
        return None;
    } else if last_quote_index.is_none() {
        return None;
    } else {
        Some(&input[first_quote_index.unwrap()..last_quote_index.unwrap().add(1)])
    }
}
fn get_lines<'a>(text: &'a str) -> Vec<&'a str> {
    let mut vec: Vec<&str> = Vec::new();
    for i in text.lines() {
        vec.push(i);
    }
    vec
}
// fn buggy_slice() -> &str {
//     let s = String::from("temporary");
//     &s[0..4] // This should fail! - s get dropped after function ends and if we still refer to s it will be dangling pointer
// }
