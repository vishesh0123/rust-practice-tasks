// Task: Parallel Data Processing with Multiple Threads
//
// This task demonstrates:
// - Dividing data into chunks and processing them in parallel threads
// - Using thread handles and join() to collect results from worker threads
// - Handling thread panics with Result type from join()
// - Parallel sum computation across thread results
// - Parallel max-finding across thread results
// - Comparing parallel vs sequential processing approaches
//
// Key Learning: Distributing computational work across multiple threads using data partitioning can improve performance, while join() allows safe collection of results and panic detection.

use std::thread;

fn main() {
    let numbers = vec![5, 8, 9, 2, 5, 9, 6, 9, 5, 8, 6, 9, 6, 1, 2, 5, 6, 9];
    let sum = parallel_sum(numbers.clone(), 3);
    let max = parallel_find_max(numbers.clone(), 4);

    println!("sum is {}", sum);
    println!("max is {:?}", max);

    println!(
        "sum without parallel sum: {}",
        numbers.clone().iter().sum::<i32>()
    );
    println!(
        "max without find parallel max {:?}",
        numbers.clone().iter().max()
    );

    let panic_thread = thread::spawn(|| panic!("panic!!"));
    if let Err(err) = panic_thread.join() {
        println!("Thread panicked!");
    }
}

fn parallel_sum(numbers: Vec<i32>, num_threads: usize) -> i32 {
    println!("Parallel Sum : Numbers : {:?}", numbers);
    if numbers.is_empty() {
        return 0;
    }
    let mut handles = Vec::new();

    for i in numbers.chunks(num_threads) {
        let vec = i.to_vec();
        let t = thread::spawn(move || -> i32 {
            let sum = vec.iter().sum();
            println!("Parallel Sum: Chunk {:?} , Sum: {}", vec, sum);
            sum
        });
        handles.push(t);
    }
    handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .sum()
}

fn parallel_find_max(numbers: Vec<i32>, num_threads: usize) -> Option<i32> {
    if numbers.is_empty() {
        return None;
    }
    let mut handles = Vec::new();

    for i in numbers.chunks(num_threads) {
        let vec = i.to_vec();
        let t = thread::spawn(move || -> Option<i32> { vec.into_iter().max() });
        handles.push(t);
    }
    handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .map(|res| if res.is_none() { 0 } else { res.unwrap() })
        .max()
}
