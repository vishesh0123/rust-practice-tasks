// Task: String Slicing and Text Parsing
//
// This task demonstrates:
// - String slicing with indexing syntax [start..end]
// - Using find() and rfind() to locate characters in strings
// - Extracting string slices between specific positions
// - Parsing structured text (HTTP requests and file paths)
// - Working with lifetime annotations for borrowed string data
//
// Key Learning: String slices allow you to reference portions of a string without copying data, and combined with find() methods, you can parse and extract meaningful information from text.

use std::ops::Add;

fn main() {
    let cmd1 = parse_command("GET /api/users HTTP/1.1");
    let cmd2 = parse_command("PUT /api/collections HTTP/1.1");
    let f1 = get_file_extension("name.file.rs");
    let f2 = get_file_extension("name");
    println!("cmd1: {:?}", cmd1);
    println!("cmd2: {:?}", cmd2);
    println!("f1: {:?}", f1);
    println!("f2: {:?}", f2);
}
fn parse_command(input: &str) -> (&str, &str, &str) {
    let first_whitespace_index = input.find(' ');
    let method = &input[0..first_whitespace_index.unwrap()];
    let second_whitespace_index = &input[first_whitespace_index.unwrap().add(1)..].find(' ');
    let path = &input[first_whitespace_index.unwrap().add(1)
        ..second_whitespace_index
            .unwrap()
            .add(first_whitespace_index.unwrap())
            .add(1)];
    let protocol = &input[second_whitespace_index
        .unwrap()
        .add(first_whitespace_index.unwrap())
        .add(2)..];
    (method, path, protocol)
}
fn get_file_extension(filename: &str) -> Option<&str> {
    let find_last_dot = filename.rfind('.');
    if let Some(index) = find_last_dot {
        Some(&filename[index..])
    } else {
        None
    }
}
