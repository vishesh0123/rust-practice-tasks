// Task: Merging and Combining Multiple Streams
//
// This task demonstrates:
// - Converting channels into streams with ReceiverStream
// - Merging multiple streams with merge()
// - Applying stream adaptors like throttle() and timeout()
// - Handling errors from stream operations
// - Spawning concurrent tasks that send data to channels
//
// Key Learning: Multiple streams can be merged together, throttled, and composed
// to build complex async data pipelines with error handling.

use std::{pin::pin, time::Duration};

use trpl::{ReceiverStream, StreamExt};

fn main() {
    trpl::run(async {
        let (tx1, rx1) = trpl::channel::<&str>();
        let (tx2, rx2) = trpl::channel::<&str>();

        let receiver1 = ReceiverStream::from(rx1);
        let receiver2 = ReceiverStream::from(rx2).throttle(Duration::from_millis(200));
        let merged = receiver1.merge(receiver2).timeout(Duration::from_secs(1));
        let tx1_cl = tx1.clone();
        let tx2_cl = tx2.clone();

        let mut merged_stream = pin!(merged);

        trpl::spawn_task(async move {
            let vec = vec!["A1", "A2", "A3", "A4", "A5"];
            for i in vec {
                trpl::sleep(Duration::from_millis(100)).await;
                tx1_cl.send(i).unwrap();
            }
        });
        trpl::spawn_task(async move {
            let vec = vec!["B1", "B2", "B3", "B4", "B5"];
            for i in vec {
                trpl::sleep(Duration::from_millis(150)).await;
                tx2_cl.send(i).unwrap();
            }
        });

        while let Some(res) = merged_stream.next().await {
            match res {
                Ok(str) => {
                    println!("Received: {}", str)
                }
                Err(err) => {
                    println!("Error: {}", err);
                    drop(tx1);
                    drop(tx2);
                    break;
                }
            }
        }
    })
}
