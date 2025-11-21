// Task: Borrowing Strings with Immutable References
//
// This task demonstrates:
// - How to borrow a String using immutable references (&String)
// - Passing references to functions without transferring ownership
// - Multiple operations on borrowed data without modification
// - The compile-time guarantees of Rust's borrow checker
//
// Key Learning: Immutable references allow you to read and analyze data without taking ownership, enabling code reuse and efficient memory management.

fn main() {
    let str = String::from("Currently Learning Ref and Borrow");
    let res = analyze_string(&str);
    println!("Orignal string : {}", str);
    println!("analysis res {:?} ", res);
}

fn analyze_string(str: &String) -> (usize, usize, bool) {
    let len = str.len();
    let num_of_words = str.split(' ').collect::<Vec<&str>>().len();
    let contains_a = str.contains('a');
    (len, num_of_words, contains_a)
}
