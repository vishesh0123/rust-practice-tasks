use std::{
    pin::{Pin, pin},
    time::{Duration, Instant},
};

fn main() {
    trpl::run(async {
        let start = Instant::now();
        let fut1 = pin!(download("file1.bin", 10));
        let fut2 = pin!(download("file2.bin", 50));
        let fut3 = pin!(download("file3.bin", 5));
        let fut4 = pin!(download("file4.bin", 15));
        let fut5 = pin!(download("file5.bin", 45));
        let futs: Vec<Pin<&mut dyn Future<Output = String>>> = vec![fut1, fut2, fut3, fut4, fut5];

        trpl::join_all(futs).await;
        let end = start.elapsed().as_millis();
        println!("Total time taken {} ms", end);
    })
}

async fn download(filename: &str, size_mb: u32) -> String {
    println!("Downloading {}", filename);
    trpl::sleep(Duration::from_millis(size_mb as u64 * 100)).await;
    println!("Completed {}", filename);
    filename.to_string()
}
