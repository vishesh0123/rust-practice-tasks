// Task: Concurrent vs Sequential Thread Execution
//
// This task demonstrates:
// - Creating multiple threads with thread::spawn
// - Collecting and joining threads using handles
// - Comparing execution time between concurrent and sequential thread execution
// - Understanding how concurrent execution reduces total runtime
//
// Key Learning: Spawning multiple threads concurrently and collecting their handles allows parallel execution, significantly reducing total execution time compared to running tasks sequentially.

use std::{
    thread,
    time::{Duration, Instant},
};

fn main() {
    let start_duration = Instant::now();
    println!("concurrent version : ");
    println!("Main: Starting workers...");
    let t1 = thread::spawn(|| {
        for i in 1..=10 {
            thread::sleep(Duration::from_millis(100));
        }
    });
    let t2 = thread::spawn(|| {
        for i in 'a'..='j' {
            println!("Thread 2. {}", i);
            thread::sleep(Duration::from_millis(150));
        }
    });
    let t3 = thread::spawn(|| {
        for i in 1..=5 {
            let square = i * i;
            println!("Thread 3. square of {} is {}", i, square);
        }
    });
    let handles = vec![t1, t2, t3];
    println!("Main: Waiting for workers...");
    handles.into_iter().for_each(|th| th.join().unwrap());
    println!("Main: All workers done!");
    println!(
        "concurrent version ends here .. Time taken {:?} milliseconds\n\n\n",
        start_duration.elapsed().as_millis()
    );

    // sequential version
    let start_duration = Instant::now();
    println!("sequential version : ");
    println!("Main: Starting workers...");
    let t1 = thread::spawn(|| {
        for i in 1..=10 {
            thread::sleep(Duration::from_millis(100));
        }
    });
    t1.join().unwrap();
    let t2 = thread::spawn(|| {
        for i in 'a'..='j' {
            println!("Thread 2. {}", i);
            thread::sleep(Duration::from_millis(150));
        }
    });
    t2.join().unwrap();
    let t3 = thread::spawn(|| {
        for i in 1..=5 {
            let square = i * i;
            println!("Thread 3. square of {} is {}", i, square);
        }
    });
    t3.join().unwrap();
    println!("Main: All workers done!");
    println!(
        "sequential version ends here .. Time taken {:?} milliseconds",
        start_duration.elapsed().as_millis()
    );
}
