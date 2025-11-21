// Task: Linked list with shared Rc ownership
//
// This task demonstrates:
// - Building linked lists with Rc<T>
// - Sharing the tail of a linked list across multiple lists
// - Tracking reference counts in linked structures
// - Length calculations in shared data structures
//
// Key Learning: Rc<T> allows multiple lists to share the same tail structure, reducing memory usage. When a list is cloned, Rc automatically increments the reference count rather than cloning the entire list.

use crate::List::{Cons, Nil};
use std::{fmt::Display, rc::Rc};

fn main() {
    let a = List::<i32>::new();
    let a = List::cons(10, a);
    let a = List::cons(5, a);
    a.print();
    println!("a ref count {}", Rc::strong_count(&a));
    println!("a len {}", a.len());

    let b = List::<i32>::new();
    let b = List::cons(3, Rc::clone(&a));
    b.print();
    println!("a ref count {}", Rc::strong_count(&a));
    println!("b len {}", b.len());

    {
        let c = List::<i32>::new();
        let c = List::cons(4, Rc::clone(&a));
        c.print();
        println!("a ref count {}", Rc::strong_count(&a));
        println!("c len {}", c.len());
    }
    println!("a ref count {}", Rc::strong_count(&a));
}

enum List<T> {
    Cons(T, Rc<List<T>>),
    Nil,
}

impl<T> List<T> {
    fn new() -> Rc<Self> {
        Rc::new(Self::Nil)
    }

    fn cons(value: T, tail: Rc<List<T>>) -> Rc<Self> {
        Rc::new(List::Cons(value, tail))
    }

    fn len(&self) -> usize {
        self._len(0)
    }

    fn _len(&self, prev_count: usize) -> usize {
        if let List::Cons(_, list) = self {
            return list._len(prev_count + 1);
        }
        prev_count
    }

    fn print(&self)
    where
        T: Display,
    {
        if let List::Cons(val, list) = self {
            print!("-> {} ", val);
            list.print();
        } else {
            println!("-> Nil");
        }
    }
}
