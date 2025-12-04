// Task: Racing Futures with yield_now
//
// This task demonstrates:
// - Racing two futures with trpl::race
// - Using yield_now() to allow cooperative multitasking
// - Handling CPU-intensive work in async contexts
// - Fairness in scheduling with yield points
//
// Key Learning: yield_now() creates opportunities for the runtime to switch between tasks,
// enabling fair scheduling of CPU-intensive work even without true parallelism.

fn main() {
    trpl::run(async {
        let futa = cpu_intensive_work("Task A", 100_000);

        let futb = cpu_intensive_work("Task B", 50_000);

        let res = trpl::race(futa, futb).await;
        match res {
            trpl::Either::Left(res) => {
                println!("Task A Won!")
            }
            trpl::Either::Right(res) => {
                println!("Task B Won!")
            }
        }
    })
}

// without yield_now it will compute task a fully as there is no await point where we can shift
// control to runtime so that runtime can execute B
async fn cpu_intensive_work(name: &str, iteration: u32) {
    let mut sum: u64 = 0;
    for i in 0..=iteration {
        sum += i as u64 * i as u64;
        if i % 10_000 == 0 {
            println!(
                "{name}. Progress: {} %",
                i as f64 / iteration as f64 * 100.0
            );
            trpl::yield_now().await;
        }
    }
    println!("{name} completed with result: {sum}");
}
