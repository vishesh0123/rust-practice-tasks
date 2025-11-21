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
