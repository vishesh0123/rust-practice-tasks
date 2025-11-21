// Task: Simple Thread Pool Implementation
//
// This task demonstrates:
// - Implementing a custom thread pool structure
// - Using JoinHandle to manage worker threads
// - Executing closures on worker threads through execute()
// - Joining all threads with join_all() to wait for completion
// - Comparing performance: thread pool vs sequential execution
// - Understanding how thread reuse improves efficiency
//
// Key Learning: A thread pool provides a reusable pool of worker threads that can execute tasks concurrently, avoiding the overhead of creating new threads for each job while simplifying concurrent execution compared to manual thread management.

use std::{
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

fn main() {
    let mut tp = ThreadPool::new(4);
    let start = Instant::now();
    tp.execute(|| simulate_work(1, 10));
    tp.execute(|| simulate_work(2, 100));
    tp.execute(|| simulate_work(3, 10));
    tp.execute(|| simulate_work(4, 90));
    tp.execute(|| simulate_work(5, 10));
    tp.execute(|| simulate_work(6, 89));
    tp.execute(|| simulate_work(7, 10));
    tp.execute(|| simulate_work(8, 10));
    tp.execute(|| simulate_work(9, 10));
    tp.execute(|| simulate_work(10, 10));
    tp.join_all();
    let duration = start.elapsed();
    println!("All tasks completed in: {:?}ms", duration.as_millis());

    // sequential execution for comparison
    let start = Instant::now();
    simulate_work(1, 10);
    simulate_work(2, 100);
    simulate_work(3, 10);
    simulate_work(4, 90);
    simulate_work(5, 10);
    simulate_work(6, 89);
    simulate_work(7, 10);
    simulate_work(8, 10);
    simulate_work(9, 10);
    simulate_work(10, 10);
    let duration = start.elapsed();
    println!(
        "All tasks completed sequentially in: {:?}ms",
        duration.as_millis()
    );
}

struct ThreadPool {
    workers: Vec<JoinHandle<()>>,
}

impl ThreadPool {
    fn new(size: usize) -> Self {
        ThreadPool {
            workers: Vec::new(),
        }
    }

    fn execute<F>(&mut self, job: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let t = thread::spawn(job);
        self.workers.push(t);
    }

    fn join_all(self) {
        self.workers
            .into_iter()
            .for_each(|handle| handle.join().unwrap());
    }
}

fn simulate_work(id: usize, duartion_ms: u64) {
    println!("worker {} starting...", id);
    thread::sleep(Duration::from_millis(duartion_ms));
    println!("worker {} finished...", id);
}
