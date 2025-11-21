// Task: Weak references for tree parent-child relationships
//
// This task demonstrates:
// - Using Weak<T> to prevent circular reference cycles
// - Parent-child relationships without ownership cycles
// - Strong vs weak reference counts
// - upgrade() to safely convert Weak to Rc
//
// Key Learning: Weak<T> creates non-owning references that don't prevent garbage collection. In a tree, children own their parents through Weak<T> while parents own their children through Rc<T>, preventing cycles while maintaining valid parent references when parents exist.

use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

fn main() {
    let leaf = Node::new(3);
    {
        let branch = Node::new(5);
        println!(
            "leaf strong={}, weak={}",
            Rc::strong_count(&leaf),
            Rc::weak_count(&leaf)
        );
        println!(
            "branch strong={}, weak={}",
            Rc::strong_count(&branch),
            Rc::weak_count(&branch)
        );
        Node::add_child(&branch, Rc::clone(&leaf));
        println!(
            "After adding child:\n\tleaf strong={}, weak={}",
            Rc::strong_count(&leaf),
            Rc::weak_count(&leaf)
        );
        println!(
            "\tbranch strong={}, weak={}",
            Rc::strong_count(&branch),
            Rc::weak_count(&branch)
        );
        println!("leaf parent={:?}", leaf.parent.borrow().upgrade());
    }
    println!(
        "After branch drops: \n\tleaf strong={}, weak={}",
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf)
    );
    println!("leaf parent={:?}", leaf.parent.borrow().upgrade());
}

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,      // Parent is Weak (non-owning)
    children: RefCell<Vec<Rc<Node>>>, // Children are strong (owning)
}

impl Node {
    fn new(value: i32) -> Rc<Self> {
        Rc::new(Self {
            value,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    fn add_child(parent: &Rc<Node>, child: Rc<Node>) {
        *Rc::clone(&child).parent.borrow_mut() = Rc::downgrade(parent);
        (*parent.children.borrow_mut()).push(child);
    }
}
