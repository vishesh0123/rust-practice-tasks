// Task: Integrating Blocking Code with Async
//
// This task demonstrates:
// - Spawning OS threads for blocking CPU-bound work
// - Communicating between threads and async tasks via channels
// - Converting channels to streams with ReceiverStream
// - Consuming stream data in async contexts
// - Coordinating synchronous and asynchronous code
//
// Key Learning: OS threads handle blocking work while channels enable communication
// between sync and async code, allowing integration of CPU-bound tasks into async applications.

use std::{thread, time::Duration};

use trpl::{ReceiverStream, StreamExt};

fn main() {
    trpl::run(async {
        let (tx, rx) = trpl::channel::<String>();

        let tx1 = tx.clone();
        let tx2 = tx.clone();
        let mut receiver = ReceiverStream::from(rx);
        thread::spawn(move || cpu_bound_task_blocking("Video1", 20, tx1));
        thread::spawn(move || cpu_bound_task_blocking("Video2", 100, tx2));
        thread::spawn(move || cpu_bound_task_blocking("Video3", 50, tx));

        while let Some(res) = receiver.next().await {
            println!("Received: {}", res);
        }
    })
}

fn cpu_bound_task_blocking(task: &str, size_mb: u32, sender: trpl::Sender<String>) {
    // total time = size_mb * 100 ms
    sender
        .send(format!("Encoding Task : {} Started !", task))
        .unwrap();
    for i in 1..=4 {
        thread::sleep(Duration::from_millis(size_mb as u64 * 25));
        sender
            .send(format!("Encoding Task : {}. Progress {}% ", task, i * 25))
            .unwrap();
    }
}
