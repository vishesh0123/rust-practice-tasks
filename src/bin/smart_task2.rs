// Task: Custom Smart Pointer with Deref and DerefMut traits
//
// This task demonstrates:
// - Implementing the Deref trait for custom types
// - Implementing the DerefMut trait for mutable dereferencing
// - Deref coercion in Rust
// - Using smart pointers to wrap Box<T>
//
// Key Learning: Deref and DerefMut traits allow custom smart pointers to behave like references through deref coercion. This enables seamless access to the inner value without explicit method calls.

use std::ops::{Deref, DerefMut};

fn main() {
    let mut new_sp = MySmartPointer::new("rust".to_string());
    // here &new_sp is &MySmartPointer -> &Box -> &String -> &str
    // deref called once
    print_length(&new_sp);


    // here deref mut called once
    *new_sp = "rustt".to_string();
    println!("new_sp {:?}", new_sp);
}

#[derive(Debug)]
struct MySmartPointer<T>(Box<T>);

impl<T> MySmartPointer<T> {
    fn new(value: T) -> Self {
        Self(Box::new(value))
    }
}

impl<T> Deref for MySmartPointer<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        println!("deref called");
        &self.0
    }
}

impl<T> DerefMut for MySmartPointer<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        println!("deref mut called");
        &mut self.0
    }
}

fn print_length(s: &str) {
    println!("len: {}", s.len());
}
