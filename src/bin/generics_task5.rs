use std::fmt::Debug;

fn main() {
    let mut s = Stack::new();
    s.push(2);
    s.push(25);
    s.push(28);
    s.push(29);
    s.push(23);
    s.print_stack();
    println!("peek - {:?}", s.peek());
    s.pop();
    s.print_stack();

    s.clone().map_stack(|res| res.to_string()).print_stack();

    s.clone().filter_stack(|res| res % 2 == 0).print_stack();

    for i in s.into_iter() {
        println!("{}", i);
    }
    // no longer we can use s now
}

#[derive(Debug, Clone)]
struct Stack<T> {
    elements: Vec<T>,
}

impl<T: Debug> Stack<T> {
    fn new() -> Self {
        Self {
            elements: Vec::new(),
        }
    }

    fn push(&mut self, item: T) {
        self.elements.push(item);
    }
    fn pop(&mut self) -> Option<T> {
        self.elements.pop()
    }
    fn peek(&self) -> Option<&T> {
        self.elements.iter().last()
    }
    fn len(&self) -> usize {
        self.elements.len()
    }
    fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    fn into_iter(self) -> impl Iterator<Item = T> {
        self.elements.into_iter().rev()
    }

    fn filter_stack<F>(self, mut predicate: F) -> Stack<T>
    where
        F: FnMut(&T) -> bool,
    {
        let mut vec = Vec::<T>::new();
        for i in self.into_iter() {
            if predicate(&i) {
                vec.push(i);
            }
        }
        Stack { elements: vec }
    }

    fn map_stack<U, F>(self, mut f: F) -> Stack<U>
    where
        F: FnMut(T) -> U,
    {
        let mut vec = Vec::<U>::new();
        for i in self.into_iter() {
            vec.push(f(i));
        }
        Stack { elements: vec }
    }

    fn print_stack(&self) {
        println!("{:?}", self);
    }
}
