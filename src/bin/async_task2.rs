// Task: Lazy Futures and join3
//
// This task demonstrates:
// - Creating async closures that are not immediately executed
// - Using `trpl::join3()` to combine three futures concurrently
// - The laziness of futures (work doesn't start until awaited)
// - Using `join3()` to wait for all three futures and collect their results
//
// Key Learning: Futures are lazy and do not execute until explicitly awaited. `join3()` provides a convenient way to await exactly three futures concurrently and retrieve all their results.

use std::{
    thread,
    time::{Duration, Instant},
};

fn main() {
    let f1 = async { print_and_delay(1, 300).await };
    let f2 = async { print_and_delay(2, 200).await };
    let f3 = async { print_and_delay(3, 100).await };
    println!("All futures created");
    let start = Instant::now();
    thread::sleep(Duration::from_millis(500));
    println!("About to await futures");
    trpl::run(async {
        let (id1, id2, id3) = trpl::join3(f1, f2, f3).await;
        println!("id1: {} , id2 {} , id3 {}", id1, id2, id3);
    });
    let end = start.elapsed().as_millis();
    println!("Total time taken {} ms", end);
}

async fn print_and_delay(id: u32, delay: u64) -> u32 {
    println!("Future {} started!", id);
    trpl::sleep(Duration::from_millis(delay)).await;
    println!("Future {} completed!", id);
    id
}
