// Task: Trait Bounds and Generic Implementation Constraints
//
// This task demonstrates:
// - Generic struct with single type parameter (Pair<T>)
// - Using trait bounds (Display + PartialOrd) to constrain generic types
// - Implementing different traits for the same generic struct
// - Separating implementations based on trait requirements
// - Method availability controlled by trait bounds
//
// Key Learning: Trait bounds allow us to write generic code that works with any type satisfying specific requirements, providing flexibility while ensuring type safety and specific capabilities.

use std::{cmp::Ordering, fmt::Display};

fn main() {
    let p1 = Pair::new(5, 6);
    p1.cmp_display();

    let p2 = Pair::new("Hello".to_string(), "World".to_string());
    p2.cmp_display();

    println!("p1 {:?}", p1);
    println!("swap p1 {:?}", p1.swap());
}

#[derive(Debug)]
struct Pair<T> {
    first: T,
    second: T,
}

impl<T: Display + PartialOrd> Pair<T> {
    fn new(first: T, second: T) -> Self {
        Self { first, second }
    }
    fn cmp_display(&self) {
        let res = self.first.partial_cmp(&self.second);
        match res {
            Some(Ordering::Equal) => {
                println!("Both are equal.")
            }
            Some(Ordering::Greater) => {
                println!("{} is larger", self.first)
            }
            Some(Ordering::Less) => {
                println!("{} is larger", self.second);
            }
            _ => {}
        }
    }
}

impl<T> Pair<T> {
    fn swap(self) -> Self {
        Self {
            first: self.second,
            second: self.first,
        }
    }
}
