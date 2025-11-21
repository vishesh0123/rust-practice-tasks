// Task: Understanding Send and Sync Traits
//
// This task demonstrates:
// - Why Rc (Reference Counting) is not Send-safe in multithreaded contexts
// - Why RefCell allows interior mutability but is not thread-safe (Send)
// - Arc as the thread-safe alternative to Rc
// - Mutex as the thread-safe alternative to RefCell
// - Creating custom types with Send but not Sync using PhantomData<Cell<>>
// - Marker traits and their role in enforcing thread-safety at compile time
// - Testing types with Send/Sync trait bounds
//
// Key Learning: Send and Sync traits enforce thread-safety constraints at compile time. Rc and RefCell are not thread-safe because their internal counters/state can be accessed concurrently; Arc and Mutex solve this with atomic operations and locks.

use std::{
    cell::{Cell, RefCell},
    marker::PhantomData,
    rc::Rc,
    sync::{Arc, Mutex},
    thread,
};

fn main() {
    let data = Rc::new(5);
    // compilation error as Rc doesnt implement send , internally rc increments ref count.
    // so more than one threads can try to increment counter at the same time which creates
    // race conditions
    // thread::spawn(move || {
    //     println!("data is {}", data);
    // });
    let data = Arc::new(5);
    let t1 = thread::spawn(move || {
        println!("data is {}", data);
    });

    let data = Arc::new(RefCell::new(5));
    // refcell implements send. but it provides interior mutability so with immutable ref also
    // we can mutate value but in multithreading env , two or more threads can try to mutate
    // through ref at the same time.
    // thread::spawn(move || {
    //     println!("data is {:?}", data);
    // });

    let data = Arc::new(Mutex::new(5));
    let t2 = thread::spawn(move || {
        println!("data is {:?}", data);
    });

    let ct = MyBox {
        value: 5,
        _marker: PhantomData,
    };
    test_send(ct);

    // this will fail
    // test_sync(ct);
    // test_both(ct);
    t1.join().unwrap();
    t2.join().unwrap();
}

// custom type thats send but not sync
struct MyBox<T> {
    value: T,
    _marker: PhantomData<Cell<()>>,
}

fn test_send(t: impl Send) {}

fn test_sync(t: impl Sync) {}

fn test_both(t: impl Send + Sync) {}
