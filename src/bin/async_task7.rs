use std::{
    pin::Pin,
    time::{Duration, Instant},
};

fn main() {
    trpl::run(async {
        let start = Instant::now();
        let collec = vec![
            ("file1.bin", 10),
            ("file2.bin", 50),
            ("file3.bin", 5),
            ("file4.bin", 15),
            ("file5.bin", 45),
        ];
        let futs: Vec<Pin<Box<dyn Future<Output = String>>>> = collec
            .into_iter()
            .map(|collec| {
                Box::pin(download(collec.0, collec.1)) as Pin<Box<dyn Future<Output = String>>>
            })
            .collect();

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
