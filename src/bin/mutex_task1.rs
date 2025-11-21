// Task: Shared Mutable State with Mutex and Arc
//
// This task demonstrates:
// - Using Mutex to protect shared mutable state in threads
// - Combining Arc and Mutex for thread-safe shared access
// - Lock scope management and automatic lock release
// - Comparing Arc<Mutex<T>> approach vs MPSC channel approach for shared state
// - Performance implications of lock contention when holding locks during operations
// - Timing analysis of different synchronization approaches
//
// Key Learning: Arc<Mutex<T>> allows safe mutable access across threads, but holding locks while performing work causes contention. Channels often provide better performance when moving data between threads rather than sharing mutable state.

use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

fn main() {
    let data = Mutex::new(0);
    {
        let mut data = data.lock().unwrap();
        *data += 1;
    } // lock released quickly as scope ends
    println!("data: {:?}", data);

    let start = Instant::now();
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..10 {
        let counter_cl = Arc::clone(&counter);
        let t = thread::spawn(move || {
            let mut lock = counter_cl.lock().unwrap();
            *lock += 100;
        });
        handles.push(t);
    }
    handles
        .into_iter()
        .for_each(|handle| handle.join().unwrap());
    let end = start.elapsed().as_micros();
    println!(
        "final counter(shared state approach) : {}. Time Taken {} µs",
        *counter.lock().unwrap(),
        end
    );

    // with channels code  not much complex
    let start = Instant::now();
    let mut counter = 0;
    let (tx, rx) = mpsc::channel();
    for _ in 0..10 {
        let tx_cl = tx.clone();
        thread::spawn(move || {
            tx_cl.send(100).unwrap();
        });
    }
    drop(tx);
    for incr in rx {
        counter += incr;
    }
    let end = start.elapsed().as_micros();
    println!(
        "final counter(channel approach) :  {}. Time taken {} µs",
        counter, end
    );

    // delayed lock holdings
    let start = Instant::now();
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..10 {
        let counter_cl = Arc::clone(&counter);
        let t = thread::spawn(move || {
            let mut lock = counter_cl.lock().unwrap();
            *lock += 100;
            thread::sleep(Duration::from_millis(100));
        });
        handles.push(t);
    }
    handles
        .into_iter()
        .for_each(|handle| handle.join().unwrap());
    let end = start.elapsed().as_micros();
    println!(
        "final counter(shared state approach- delayed lock) : {}. Time Taken {} µs",
        *counter.lock().unwrap(),
        end
    );
}
