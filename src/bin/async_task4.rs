// Task: Channels for Inter-Task Communication
//
// This task demonstrates:
// - Creating async channels using `trpl::channel()`
// - Cloning senders to pass to multiple spawned tasks
// - Sending messages from async tasks through channels
// - Receiving messages sequentially via `rx.recv().await`
// - Coordinating work across multiple concurrent tasks using message passing
//
// Key Learning: Channels enable safe message passing between async tasks, allowing tasks to communicate progress or results without sharing mutable state, making complex concurrent patterns easier to reason about.

use std::time::{Duration, Instant};

fn main() {
    trpl::run(async {
        let start = Instant::now();
        let (tx, mut rx) = trpl::channel::<String>();
        let tx1 = tx.clone();
        let tx2 = tx.clone();
        trpl::spawn_task(download_with_progress("large.bin", 12, tx1)); // total - 1200 ms
        trpl::spawn_task(download_with_progress("medium.zip", 8, tx2)); // total - 800ms
        trpl::spawn_task(download_with_progress("small.txt", 4, tx)); // total - 400 ms

        while let Some(msg) = rx.recv().await {
            println!("Received: {}", msg);
        }
        let end = start.elapsed().as_millis();
        println!("Total time taken {}ms", end);
    });
}

async fn download_with_progress(file: &str, size_mb: u32, tx: trpl::Sender<String>) {
    // total time size_mb  * 100ms
    for i in 1..5 {
        trpl::sleep(Duration::from_millis(size_mb as u64 * 25)).await;
        let msg = format!("[{}] {}% complete", file, i * 25);
        tx.send(msg).unwrap();
    }
}
