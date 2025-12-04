// Task: Complex Async Patterns with Channels and Data Aggregation
//
// This task demonstrates:
// - Spawning multiple concurrent tasks using channels for communication
// - Collecting and aggregating results from multiple async operations
// - Using structs to organize complex return data (PageResult)
// - Processing and summarizing data received through channels
// - Sorting and filtering results based on collected data
// - Implementing complex concurrent workflows with proper cleanup (drop)
//
// Key Learning: Combining spawned tasks, channels, and result aggregation enables building complex concurrent systems that fetch, process, and analyze data from multiple sources while maintaining clean separation of concerns.

use itertools::Itertools;
use std::time::{Duration, Instant};

fn main() {
    trpl::run(async {
        let start = Instant::now();
        let urls = vec![
            "https://example11111.com",
            "https://example22222222.com",
            "https://example33.com",
            "https://example4.com",
            "https://example555.com",
        ];
        let (tx, mut rx) = trpl::channel::<PageResult>();

        for i in urls {
            let tx_clone = tx.clone();
            trpl::spawn_task(async move {
                let page_res = fetch_page_info(i).await;
                tx_clone.send(page_res).unwrap();
            });
        }
        drop(tx);

        let mut results = Vec::new();
        while let Some(res) = rx.recv().await {
            println!("Received PageResult {:?}: ", res);
            results.push(res);
        }

        println!("Summary:\n");
        println!("Total pages fetched: {}", results.len());
        let (with_title, without_title) = results.iter().fold((0, 0), |mut acc, page| {
            if page.title.is_some() {
                acc.0 += 1;
            } else {
                acc.1 += 1;
            }
            acc
        });
        println!(
            "Pages with titles {}. Without titles {}",
            with_title, without_title
        );
        println!("Fastest to Slowest fetched page titles:\n");
        for i in results
            .iter()
            .filter(|page| page.title.is_some())
            .sorted_by_key(|page| page.fetch_time_ms)
        {
            print!(" -> {}", i.title.as_ref().unwrap());
        }
        let end = start.elapsed().as_millis();
        println!("\nTotal time elapsed: {}ms", end);
    });
}

#[derive(Debug)]
struct PageResult {
    url: String,
    title: Option<String>,
    fetch_time_ms: u64,
}

async fn fetch_page_info(url: &str) -> PageResult {
    let start = Instant::now();
    trpl::sleep(Duration::from_millis(url.len() as u64 * 50)).await;
    let title = if url.len() % 2 == 0 {
        let title = &url[8..];
        Some(title.to_ascii_uppercase().to_string())
    } else {
        None
    };
    let end = start.elapsed().as_millis();
    PageResult {
        url: url.to_string(),
        title,
        fetch_time_ms: end as u64,
    }
}
