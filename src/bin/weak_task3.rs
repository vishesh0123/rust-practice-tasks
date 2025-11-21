// Task: Observer pattern using Weak references
//
// This task demonstrates:
// - Observer pattern implementation with Weak<T>
// - Trait objects with Weak references
// - Subject notifying multiple observers
// - Automatic observer cleanup when dropped
//
// Key Learning: The observer pattern stores observers as Weak<dyn Observer> in the subject. This allows observers to be dropped independently without preventing the subject from functioning. When an observer is dropped, the weak reference becomes invalid and is skipped during notification.

use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

fn main() {
    let subject = Subject::new();

    let ob1: Rc<dyn Observer> = Rc::new(ConsoleObserver);
    let ob2: Rc<dyn Observer> = Rc::new(ConsoleObserver);
    let ob3: Rc<dyn Observer> = Rc::new(CountingObserver {
        count: RefCell::new(0),
    });

    subject.attach(&ob1);
    subject.attach(&ob2);
    subject.attach(&ob3);
    subject.set_state(10);
    drop(ob1);
    subject.set_state(20);

    // I have no idea how to convert Rc<dyn Observer> to Rc<CountingObserver> so that I can print count
    // println!("count {:?}", ob3);
}

trait Observer {
    fn update(&self, value: i32);
}

struct ConsoleObserver;

impl Observer for ConsoleObserver {
    fn update(&self, value: i32) {
        println!("console: value updated to {}", value);
    }
}

struct CountingObserver {
    count: RefCell<usize>,
}

impl Observer for CountingObserver {
    fn update(&self, value: i32) {
        println!("CountingObserver: value updated to {}", value);
        *self.count.borrow_mut() += 1;
    }
}

struct Subject {
    state: RefCell<i32>,
    observers: RefCell<Vec<Weak<dyn Observer>>>,
}

impl Subject {
    fn new() -> Rc<Self> {
        Rc::new(Self {
            state: RefCell::new(0),
            observers: RefCell::new(Vec::new()),
        })
    }
    fn attach(&self, observer: &Rc<dyn Observer>) {
        (*self.observers.borrow_mut()).push(Rc::downgrade(observer));
    }
    fn set_state(&self, value: i32) {
        *self.state.borrow_mut() = value;
        self.notify();
    }
    fn notify(&self) {
        for i in self.observers.borrow().iter() {
            if let Some(observer) = i.upgrade() {
                observer.update(*self.state.borrow());
            }
        }
    }
}
