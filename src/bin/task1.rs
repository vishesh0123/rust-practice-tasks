// Task: Demonstrate the difference between Copy and Move semantics in Rust
//
// This task explores:
// - Types that implement the Copy trait (primitives like i32, bool) vs types that don't (String, Vec)
// - How ownership is transferred when passing values to functions
// - Using clone() to create explicit copies of non-Copy types to retain ownership
// - Stack-allocated vs heap-allocated data
//
// Key Learning: Understanding when values are copied vs moved is fundamental to Rust's
// ownership system. Copy types can be used after being passed to functions, while
// non-Copy types must be cloned if you want to retain access to them.

fn main() {
    let str = String::from("Hello"); // this doesnt implement copy trait stored in heap
    let num = 4_i32; // implements copy trait and stack only
    let is_true = true; // implements copy trait and stack only
    let collec = vec![1, 1, 1, 1]; // doesnt implement copy trait and stored in heap

    move_it(str.clone()); // moved if we do not use clone
    move_it(num); // copied
    move_it(is_true); // copied
    move_it(collec.clone()); // moved if we do not use clone

    println!("str {}", str);
    println!("num {}", num);
    println!("is true {}", is_true);
    println!("collec {:?}", collec);
}

fn move_it<T>(_param: T) {}
