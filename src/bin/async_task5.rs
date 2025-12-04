// Task: Racing Futures and Timeout Patterns
//
// This task demonstrates:
// - Using `trpl::race()` to execute two futures concurrently and return the first result
// - Implementing timeout logic with a separate async function
// - Pattern matching on `Either::Left` (success) and `Either::Right` (timeout)
// - Handling success and error cases from racing futures
// - Practical timeout patterns for async operations
//
// Key Learning: `race()` allows you to implement timeout patterns and competitive operations where the first future to complete determines the outcome, useful for operations that need timeouts or fallback handling.

use std::time::Duration;

use trpl::Either;

fn main() {
    trpl::run(async {
        let f1 = fetch_data("https://fast-api.com", 200);
        let f2 = fetch_data("https://slow-api.com", 1000);
        let f3 = fetch_data("https://medium-api.com", 400);

        match trpl::race(f1, timeout(500)).await {
            Either::Left(res) => {
                println!("Fetch Success: {}", res.unwrap());
            }
            Either::Right(res) => {
                println!("Timed out {}", res.err().unwrap());
            }
        }
        match trpl::race(f2, timeout(500)).await {
            Either::Left(res) => {
                println!("Fetch Success: {}", res.unwrap());
            }
            Either::Right(res) => {
                println!("Timed out {}", res.err().unwrap());
            }
        }
        match trpl::race(f3, timeout(500)).await {
            Either::Left(res) => {
                println!("Fetch Success: {}", res.unwrap());
            }
            Either::Right(res) => {
                println!("Timed out {}", res.err().unwrap());
            }
        }
    });
}

async fn fetch_data(url: &str, delay_ms: u64) -> Result<String, String> {
    trpl::sleep(Duration::from_millis(delay_ms)).await;
    Ok(format!("Data from {}", url))
}

async fn timeout(duration_ms: u64) -> Result<String, String> {
    trpl::sleep(Duration::from_millis(duration_ms)).await;
    Err(format!("Timeout after {} ms", duration_ms))
}
