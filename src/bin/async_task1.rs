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
