// Task: Concurrent Futures with join
//
// This task demonstrates:
// - Creating multiple async functions that return futures
// - Combining futures with `trpl::join()` for concurrent execution
// - Measuring execution time to verify concurrent (not sequential) behavior
// - The difference between creating futures and awaiting them
//
// Key Learning: Using `join()` allows multiple futures to execute concurrently, completing in the time of the longest future rather than the sum of all durations.

use std::time::{Duration, Instant};

fn main() {
    let fut1 = delayed_message("Message 1 ", 1000);
    let fut2 = delayed_message("message 2", 500);

    let start = Instant::now();
    trpl::run(async {
        let a = trpl::join(fut1, fut2).await;
        println!("fut1 res : {},fut2 res {}", a.0, a.1);
    });
    let end = start.elapsed().as_millis();
    println!("took {} ms", end);
}

async fn delayed_message(message: &str, delay: u64) -> String {
    trpl::sleep(Duration::from_millis(delay)).await;
    message.to_string()
}
