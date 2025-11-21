// Task: Advanced Thread Pool with Channel-Based Job Queue
//
// This task demonstrates:
// - Implementing a thread pool with a job queue using MPSC channels
// - Worker threads listening for jobs in a loop
// - Using Arc<Mutex<>> to share the receiver across worker threads
// - Graceful shutdown by dropping the sender to signal job completion
// - Type alias for closures: Box<dyn FnOnce() + Send + 'static>
// - Separating producer (ThreadPool) from consumers (Worker threads)
//
// Key Learning: A production-ready thread pool uses channels to decouple job submission from execution, allowing multiple worker threads to process jobs from a shared queue without direct synchronization overhead compared to simpler approaches.

use std::{
    sync::{Arc, Mutex, mpsc},
    thread::{self, JoinHandle},
    time::Duration,
};

fn main() {
    let pool = ThreadPool::new(4);

    for i in 0..10 {
        pool.execute(move || {
            println!("Job {} starting", i);
            thread::sleep(Duration::from_millis(100));
            println!("Job {} done", i);
        });
    }
    thread::sleep(Duration::from_secs(1));
    drop(pool);
    thread::sleep(Duration::from_secs(10));
}

type Job = Box<dyn FnOnce() + Send + 'static>;
struct ThreadPool {
    workers: Vec<Worker>,
    sender: mpsc::Sender<Job>,
}

struct Worker {
    id: usize,
    thread: JoinHandle<()>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Self {
        let thread = thread::spawn(move || {
            loop {
                let job = receiver.lock().unwrap().recv();
                match job {
                    Ok(job) => {
                        println!("Worker {} executing job", id);
                        job();
                    }
                    Err(_) => {
                        println!("Worker {} shutting down", id);
                        break;
                    }
                }
            }
        });
        Worker { id, thread }
    }
}

impl ThreadPool {
    fn new(size: usize) -> Self {
        let (tx, rx) = mpsc::channel();
        let mut workers = Vec::with_capacity(size);
        let receiver = Arc::new(Mutex::new(rx));
        for i in 0..size {
            workers.push(Worker::new(i, Arc::clone(&receiver)));
        }

        Self {
            workers,
            sender: tx,
        }
    }

    fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.sender.send(Box::new(f)).unwrap();
    }
}
