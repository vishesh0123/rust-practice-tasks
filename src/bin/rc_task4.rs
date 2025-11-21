// Task: Circular reference and memory leak with Rc and RefCell
//
// This task demonstrates:
// - Creating circular references unintentionally
// - Reference cycle memory leaks
// - Using RefCell with Rc for interior mutability
// - Why Weak references are needed to prevent cycles
//
// Key Learning: Circular references with Rc cause memory leaks because reference counts never reach zero. Node A references B and B references A, so both persist indefinitely even when no longer needed. Weak references solve this by not contributing to the reference count.

use std::{cell::RefCell, fmt::Debug, rc::Rc};

fn main() {
    let node_a = Node::new("A".to_string());
    let node_b = Node::new("B".to_string());
    println!("ref count a {}", Rc::strong_count(&node_a));
    println!("ref count b {}", Rc::strong_count(&node_b));
    Node::set_next(&node_a, Rc::clone(&node_b));

    Node::set_next(&node_b, Rc::clone(&node_a));
    // here it makes ref cycles and leaks memory because when it tries to cleanup B..
    // it cant be cleaned up as occupied by a , when it tries to cleanup b , its occupied by a
    // this way it unables to drop anything at a time.. Weak<T> will solve this problem
    // Weak references don’t express an ownership relationship,
    // and their count doesn’t affect when an Rc<T> instance is cleaned up.
    println!("ref count a {}", Rc::strong_count(&node_a));
    println!("ref count b {}", Rc::strong_count(&node_b));

    // println!("Node A -> {:?}", node_a);
    // println!("Node B -> {:?}", node_b);
}

#[derive(Debug)]
struct Node<T: Debug> {
    value: T,
    next: RefCell<Option<Rc<Node<T>>>>,
}

impl<T: Debug> Drop for Node<T> {
    fn drop(&mut self) {
        println!("dropping node with value {:?}", self);
    }
}

impl<T: Debug> Node<T> {
    fn new(value: T) -> Rc<Self> {
        Rc::new(Self {
            value,
            next: RefCell::new(None),
        })
    }

    fn set_next(node: &Rc<Node<T>>, next: Rc<Node<T>>) {
        *node.next.borrow_mut() = Some(next)
    }
}
