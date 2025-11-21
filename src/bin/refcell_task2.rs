// Task: Combining Rc and RefCell for shared mutable data
//
// This task demonstrates:
// - Combining Rc<T> and RefCell<T> for shared mutable ownership
// - Multiple mutable references to the same data
// - Interior mutability in shared data structures
// - Observing mutations across different owners
//
// Key Learning: Rc<RefCell<T>> allows multiple owners to mutate shared data without requiring mutable references. The Rc handles shared ownership while RefCell enables interior mutability, though borrowing rules are checked at runtime.

use std::{cell::RefCell, rc::Rc};

fn main() {
    let value = Rc::new(RefCell::new(5));
    let a = List::cons(Rc::clone(&value), List::nil());
    let b = List::cons(Rc::new(RefCell::new(3)), Rc::clone(&a));
    let c = List::cons(Rc::new(RefCell::new(4)), Rc::clone(&a));
    println!("b : {:?}", b);
    println!("c:  {:?}", c);
    *value.borrow_mut() += 10;

    println!("b : {:?}", b);
    println!("c:  {:?}", c);
}

#[derive(Debug)]
pub enum List {
    Cons(Rc<RefCell<i32>>, Rc<List>),
    Nil,
}

impl List {
    fn nil() -> Rc<Self> {
        Rc::new(Self::Nil)
    }

    fn cons(value: Rc<RefCell<i32>>, tail: Rc<Self>) -> Rc<Self> {
        Rc::new(Self::Cons(value, tail))
    }
}
