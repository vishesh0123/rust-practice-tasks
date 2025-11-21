// Task: Create a custom smart pointer (MyBox) implementing Deref trait
//
// This task covers:
// - Creating a custom wrapper around Box<T>
// - Implementing the Deref trait for deref coercion
// - Combining Drop trait with a custom type
// - Using into_inner() to extract wrapped values
// - How deref coercion works with method calls
// - Generic types with trait bounds
//
// Key Learning: The Deref trait enables smart pointers to behave like regular references,
// allowing automatic dereferencing. This is how Box<T>, Rc<T>, and other smart pointers
// can be used transparently.

use std::{fmt::Debug, ops::Deref};

use num_traits::ToPrimitive;

#[derive(Debug, Clone)]
struct MyBox<T: Debug> {
    value: Box<T>,
}

impl<T: Debug + Clone> MyBox<T> {
    fn new(value: T) -> MyBox<T> {
        MyBox {
            value: Box::new(value),
        }
    }

    fn into_inner(self) -> T {
        (*self.value).clone() // here using clone as we can not move out of MyBox type as T doesnt implement copy trait
        // also we cannot move out as MyBox implements drop trait
    }

    fn move_mybox(self) {}
    fn borrow_mybox(&self) {}
}
impl<T: Debug> Drop for MyBox<T> {
    fn drop(&mut self) {
        println!("droping MyBox with value {:?}", self.value)
    }
}

impl<T: Debug> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

fn main() {
    let a = MyBox::new(MyBox::new(5));
    a.borrow_mybox(); // will not be moved here as its borrow
    println!("a {:?}", a);
    a.move_mybox(); // moved and it will be dropped

    let b = MyBox::new(MyBox::new(10));
    println!("b {:?}", b);
    let b_inner = b.into_inner(); // b moved here and returned inner value
    println!("b inner {:?}", b_inner);

    let d = MyBox::new(MyBox::new(15));
    let d_innermost_value_to_f32 = d.to_f32(); // deref coercion occurs here. and we are calling to_f32() on i32 value
    println!(
        "d_innermost_value_to_f32 {}",
        d_innermost_value_to_f32.unwrap()
    );
}
