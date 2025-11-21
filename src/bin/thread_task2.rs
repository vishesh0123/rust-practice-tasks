// Task: Ownership, Move Semantics, and Arc in Threads
//
// This task demonstrates:
// - Moving values into thread closures and ownership transfer
// - Cloning owned types (like String) before moving to threads
// - Using Arc (Atomic Reference Counting) to share immutable data across threads
// - Understanding why move closures are necessary in thread spawning
// - Distinction between cloning data vs sharing references with Arc
//
// Key Learning: Arc enables sharing immutable data across multiple threads without cloning, while maintaining memory safety through reference counting. The move keyword ensures closures take ownership, preventing dangling references.

use std::{sync::Arc, thread};

fn main() {
    // 1. Scenario A
    let vec = vec![1, 2, 3, 4, 5];
    thread::spawn(move || {
        let sum: i32 = vec.iter().sum();
        println!("sum of vec {:?} is {}", vec, sum);
    });

    // this will fail to compile as vec is moved in the thread
    // println!("{}",vec);

    //Scenario B
    let string = String::from("Hello from main");
    let cloned_str = string.clone();
    thread::spawn(move || {
        println!("string is {}", cloned_str);
    });
    println!("string: {:?}", string);

    // Scenario C
    let shared_data = Arc::new(8);
    let shared_data_clone1 = Arc::clone(&shared_data);
    let shared_data_clone2 = Arc::clone(&shared_data);
    let shared_data_clone3 = Arc::clone(&shared_data);
    // move is neccesary for threads otherwise it wont force to take ownership , it might borrow value
    // and if that closure outlives borrowed value , ref is invalid in closure.
    thread::spawn(move || println!("shared data thread1 {}", shared_data_clone1));
    thread::spawn(move || println!("shared data thread2 {}", shared_data_clone2));
    thread::spawn(move || println!("shared data thread3 {}", shared_data_clone3));
    println!("shared data : main thread: {}", shared_data);
}
