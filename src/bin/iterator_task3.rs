// Task: Advanced Iterator Techniques with Real-World Data
//
// This task demonstrates:
// - Multi-stage filtering with chained filter() calls
// - Using filter_map() to combine filtering and mapping
// - Using fold() to build collections from iterators
// - Capturing closures that reference external variables
// - Using flat_map() for nested iteration flattening
// - Using zip() and windows() for pairwise processing
// - Using sorted_by() with custom comparators
// - Using external iterator combinators (itertools crate)
//
// Key Learning: Advanced iterator patterns enable complex data transformations and analysis while maintaining functional purity and enabling the Rust compiler to generate efficient code through lazy evaluation.

use itertools::Itertools;
use std::collections::{HashMap, HashSet};

fn main() {
    let logs = vec![
        LogEntry {
            timestamp: 1000,
            level: LogLevel::Info,
            message: "Server started".to_string(),
            user_id: None,
        },
        LogEntry {
            timestamp: 2000,
            level: LogLevel::Error,
            message: "Database connection failed".to_string(),
            user_id: Some(42),
        },
        LogEntry {
            timestamp: 3000,
            level: LogLevel::Warning,
            message: "High memory usage detected".to_string(),
            user_id: Some(99),
        },
        LogEntry {
            timestamp: 4000,
            level: LogLevel::Error,
            message: "Authentication error".to_string(),
            user_id: Some(42),
        },
        LogEntry {
            timestamp: 5000,
            level: LogLevel::Debug,
            message: "Cache hit for user query".to_string(),
            user_id: Some(99),
        },
        LogEntry {
            timestamp: 6000,
            level: LogLevel::Error,
            message: "Timeout error".to_string(),
            user_id: None,
        },
        LogEntry {
            timestamp: 8000,
            level: LogLevel::Error,
            message: "Timeout1 error".to_string(),
            user_id: None,
        },
    ];
    // Problem 1: Multi-Stage Filtering
    let timestamp_threshold = 2000;
    let result = logs
        .iter()
        .filter(|l| l.timestamp > timestamp_threshold)
        .filter(|l| l.level == LogLevel::Error)
        .filter(|l| l.user_id.is_some())
        .collect::<Vec<_>>();
    println!("result : {:?}", result);

    // Problem 2: Transform and Aggregate
    let result = logs
        .iter()
        .filter(|l| l.level == LogLevel::Error || l.level == LogLevel::Warning)
        .filter_map(|l| l.user_id)
        .collect::<HashSet<_>>();

    println!("result : {:?}", result);

    // Problem 3: Group By Level

    let result = logs
        .iter()
        .fold(HashMap::<&LogLevel, usize>::new(), |mut acc, elem| {
            // using &LogLevel because otherwise here I  will need to clone elem.level
            // and if we need Loglevel without &, it is better to convert Hashmap<&LogLevel,usize> to Hashmap<LogLevel,usize> at the end
            *acc.entry(&elem.level).or_insert(0) += 1;
            acc
        });
    println!("result : {:?}", result);

    // problem 4: Complex Closure Capture
    let keywords = vec!["error", "failed", "timeout"];
    let result = logs
        .iter()
        .filter(|l| keywords.iter().filter(|k| l.message.contains(**k)).count() > 0)
        .map(|l| &l.message)
        .collect::<Vec<_>>();

    println!("result : {:?}", result);

    // Problem 5: Nested Iterator with flat_map
    let result = logs
        .iter()
        .flat_map(|l| l.message.split_whitespace())
        .collect::<HashSet<_>>();

    println!("result : {:?}", result);

    //  Problem 6: Window/Pairwise Processing
    let result = logs
        .iter()
        .zip(logs.iter().skip(1))
        .filter(|(f, s)| f.level == LogLevel::Error && s.level == LogLevel::Error)
        .collect::<Vec<_>>();

    println!("result : {:?}", result);

    // windows approach
    let result = logs
        .windows(2)
        .filter(|a| {
            a.get(0).unwrap().level == LogLevel::Error && a.get(1).unwrap().level == LogLevel::Error
        })
        .collect::<Vec<_>>();
    println!("result : {:?}", result);

    //  Problem 7: Top-N Query
    let result = logs
        .iter()
        .filter(|l| l.level == LogLevel::Error)
        .sorted_by(|a, b| {
            if a.timestamp > b.timestamp {
                std::cmp::Ordering::Less // returning less instaed of greater because i want in descending order
            } else if a.timestamp < b.timestamp {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .take(3)
        .collect::<Vec<_>>();
    println!("result : {:?}", result);
}

#[derive(Debug, Clone)]
struct LogEntry {
    timestamp: u64,
    level: LogLevel,
    message: String,
    user_id: Option<u32>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
}
