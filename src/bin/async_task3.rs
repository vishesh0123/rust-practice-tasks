// Task: Task Spawning with JoinHandles
//
// This task demonstrates:
// - Spawning independent async tasks using `trpl::spawn_task()`
// - Collecting JoinHandles to track spawned tasks
// - Awaiting multiple spawned tasks to completion
// - Re-spawning tasks for post-processing (retrieving and handling results)
// - Concurrent execution of multiple background tasks
//
// Key Learning: `spawn_task()` allows you to create independent concurrent tasks and retrieve their results later via JoinHandles, enabling powerful concurrent patterns like gathering results from multiple operations.

use std::time::{Duration, Instant};

fn main() {
    trpl::run(async {
        let start = Instant::now();
        let mut handles = Vec::new();
        let d1 = trpl::spawn_task(download_file("video.mp4", 20));
        let d2 = trpl::spawn_task(download_file("document.pdf", 5));
        let d3 = trpl::spawn_task(download_file("image.jpg", 2));
        let d4 = trpl::spawn_task(download_file("audio.mp3", 8));

        handles.push(d1);
        handles.push(d2);
        handles.push(d3);
        handles.push(d4);
        println!("All downloads started");

        // attempting bonus - After awaiting all handles,
        // print the files in the order they completed (smallest to largest).
        let final_handles = handles
            .into_iter()
            .enumerate()
            .map(|(index, handle)| {
                trpl::spawn_task(async move {
                    let filename = handle.await.unwrap();
                    println!(
                        "Joinhandle {}. , filename {} completed",
                        index + 1,
                        filename
                    );
                })
            })
            .collect::<Vec<_>>();

        for i in final_handles {
            i.await.unwrap();
        }
        let end = start.elapsed().as_millis();
        println!("Time taken {} ms", end);
    });
}

async fn download_file(filename: &str, size_mb: u32) -> String {
    println!("Starting download: {}", filename);
    trpl::sleep(Duration::from_millis(size_mb as u64 * 100)).await;
    println!("Completed download: {}", filename);
    filename.to_string()
}
