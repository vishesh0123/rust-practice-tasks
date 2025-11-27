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
