// Task: Reference counting with Rc for shared graph ownership
//
// This task demonstrates:
// - Using Rc<T> for multiple ownership in single-threaded code
// - Reference counting with strong_count tracking
// - Building graph structures with shared nodes
// - Automatic memory cleanup when ref count reaches zero
//
// Key Learning: Rc<T> enables multiple owners of the same data within a single thread. Reference counts increase with Rc::clone() and decrease when values are dropped, allowing shared ownership without garbage collection.

use std::{fmt::Display, rc::Rc};

fn main() {
    let d = GraphNode::new("D".to_string(), Vec::new());
    println!("d count {}", Rc::strong_count(&d));

    let b = GraphNode::new("B".to_string(), vec![Rc::clone(&d)]);
    println!("d count {}", Rc::strong_count(&d));

    {
        let c = GraphNode::new("C".to_string(), vec![Rc::clone(&d)]);
        println!("d count {}", Rc::strong_count(&d));

        let a = GraphNode::new("A".to_string(), vec![Rc::clone(&b), Rc::clone(&c)]);
        println!("d count {}", Rc::strong_count(&d));

        a.print_edges();
    }
    println!("d count {}", Rc::strong_count(&d));
}
struct GraphNode<T> {
    value: T,
    edges: Vec<Rc<GraphNode<T>>>,
}

impl<T> GraphNode<T> {
    fn new(value: T, edges: Vec<Rc<GraphNode<T>>>) -> Rc<Self> {
        Rc::new(Self { value, edges })
    }

    fn value(&self) -> &T {
        &self.value
    }

    fn edge_count(&self) -> usize {
        self.edges.len()
    }

    fn print_edges(&self)
    where
        T: Display,
    {
        for i in self.edges.iter() {
            print!("{} -> {} ", self.value, i.value);
            if i.edge_count() > 0 {
                i.print_edges();
            }
            print!("\n");
        }
    }
}
