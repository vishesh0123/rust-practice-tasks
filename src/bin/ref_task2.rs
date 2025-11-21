// Task: Mutable References and Borrowing Rules
//
// This task demonstrates:
// - How to create and use mutable references (&mut T)
// - The exclusive mutability rule (only one mutable reference at a time)
// - Reference lifetimes and when references are dropped
// - Modifying borrowed data through mutable references
// - Why multiple simultaneous mutable references are not allowed
//
// Key Learning: Mutable references grant exclusive access to data, ensuring data safety by preventing simultaneous mutations that could cause race conditions or undefined behavior.

fn main() {
    let mut str = String::from("  hello world  ");
    // take_two_ref(&mut str, &mut str); this will fail to compile as we are creating two mutable ref at a same time
    transform_text(&mut str); // this mut ref only lives upto transform text func. after that its dropped.
    println!("str {}", str);
    add_timestamp(&mut str); // same as transform text
    println!("str {}", str);
}

fn transform_text(str: &mut String) {
    *str = str.trim().to_string().to_uppercase();
    str.push_str(" - PROCESSED");
}
fn add_timestamp(str: &mut String) {
    str.push_str(" [2025]");
}
fn take_two_ref(str1: &mut String, str2: &mut String) {}
