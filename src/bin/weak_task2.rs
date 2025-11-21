// Task: Doubly linked list using Weak references
//
// This task demonstrates:
// - Using Weak<T> in bidirectional data structures
// - Forward and backward traversal without cycles
// - Preventing memory leaks in circular linked lists
// - Upgrade pattern for safe access to weak pointers
//
// Key Learning: A doubly linked list requires both forward and backward pointers. Using Weak for one direction prevents circular ownership cycles while still allowing bidirectional traversal. When a node is dropped, it doesn't prevent other nodes from being cleaned up.

use std::{
    cell::RefCell,
    fmt::Display,
    rc::{Rc, Weak},
};

fn main() {
    let mut dll = DoublyLinkedList::<i32>::new();
    dll.push_back(1);
    dll.push_back(2);
    dll.push_back(3);
    dll.push_back(4);
    dll.push_back(5);
    dll.print_forward();
    dll.print_backward();
}

// here we are considering prev as weak ref so if prev will be dropped we will no longer be able to traverse
// in backwork direction. we can also consider next as weak. overall we need to consider one as weak
// and one as strong to prevent from cyclic ref.
struct DLLNode<T: Display> {
    value: T,
    prev: RefCell<Weak<DLLNode<T>>>,
    next: RefCell<Option<Rc<DLLNode<T>>>>,
}

impl<T> Drop for DLLNode<T>
where
    T: Display,
{
    fn drop(&mut self) {
        println!("DLLNode dropped for value {}", self.value);
    }
}

struct DoublyLinkedList<T: Display> {
    head: Option<Rc<DLLNode<T>>>,
    tail: Weak<DLLNode<T>>,
}

impl<T: Display> DoublyLinkedList<T> {
    fn new() -> Self {
        Self {
            head: None,
            tail: Weak::new(),
        }
    }

    fn push_back(&mut self, value: T) {
        let a = &self.tail.upgrade();
        if let Some(current_tail) = a {
            let end_node = DLLNode {
                value,
                prev: RefCell::new(Rc::downgrade(current_tail)),
                next: RefCell::new(None),
            };
            *current_tail.next.borrow_mut() = Some(Rc::new(end_node));
            let end_node_rc = current_tail.next.borrow();
            self.tail = Rc::downgrade(end_node_rc.as_ref().unwrap());
        } else {
            if self.head.is_none() {
                let first_node = DLLNode {
                    value,
                    prev: RefCell::new(Weak::new()),
                    next: RefCell::new(None),
                };
                self.head = Some(Rc::new(first_node));
                let node_rc = &self.head;
                self.tail = Rc::downgrade(node_rc.as_ref().unwrap());
            }
        }
    }

    fn print_forward_recursive(node: &Rc<DLLNode<T>>) {
        let next_node = node.next.borrow();
        if next_node.is_some() {
            print!("{} ->", node.value);
            Self::print_forward_recursive(next_node.as_ref().unwrap());
        } else {
            println!("{}", node.value);
        }
    }

    fn print_backward_recursive(node: &Rc<DLLNode<T>>) {
        let prev_node = &node.prev.borrow().upgrade();
        if prev_node.is_some() {
            print!("{} ->", node.value);
            Self::print_backward_recursive(prev_node.as_ref().unwrap());
        } else {
            println!("{}", node.value);
        }
    }

    fn print_forward(&self) {
        if let Some(head) = &self.head {
            Self::print_forward_recursive(head);
        }
    }

    fn print_backward(&self) {
        if let Some(tail) = &self.tail.upgrade() {
            Self::print_backward_recursive(tail);
        }
    }
}
