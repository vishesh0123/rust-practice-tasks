// Task: Iterator Methods for Data Processing
//
// This task demonstrates:
// - Using filter(), map(), and sum() for aggregation
// - Using find() to locate elements matching criteria
// - Using all() and any() for conditional checks
// - Using collect() to transform iterators into collections
// - Using partition() to split data into two groups
// - Using take(), skip(), and enumerate() for navigation
// - Using chain() to combine multiple iterators
// - Using fold() for complex accumulation patterns
//
// Key Learning: Iterator adapters and consumers provide a declarative, functional approach to data transformation that is both expressive and composable, replacing imperative loop-based code.

use std::ops::Not;

fn main() {
    let transactions = vec![
        Transaction {
            id: 1,
            amount: 50.0,
            category: "Food".to_string(),
            is_refund: false,
        },
        Transaction {
            id: 2,
            amount: 150.0,
            category: "Entertainment".to_string(),
            is_refund: false,
        },
        Transaction {
            id: 3,
            amount: 30.0,
            category: "Food".to_string(),
            is_refund: true,
        },
        Transaction {
            id: 4,
            amount: 75.0,
            category: "Food".to_string(),
            is_refund: false,
        },
        Transaction {
            id: 5,
            amount: 200.0,
            category: "Shopping".to_string(),
            is_refund: false,
        },
    ];

    //     1. Filter and Sum
    //   - Given a list of transactions, find the total amount of all non-refund transactions in the "Food" category
    //   - Use: .filter(), .map(), .sum()

    let sum = transactions
        .iter()
        .filter(|a| a.is_refund.not() && a.category == "Food".to_string())
        .map(|t| t.amount)
        .sum::<f64>();
    println!("sum : {}", sum);

    //      2. Find First Match
    //   - Find the first transaction with amount greater than 100.0
    //   - Use: .find()

    let first = transactions.iter().find(|t| t.amount > 100.0);
    println!("first Tx {:?}", first);

    //       3. Check Conditions
    //   - Check if ALL transactions have positive amounts
    //   - Check if ANY transaction is a refund
    //   - Use: .all(), .any()

    let check = transactions.iter().all(|t| t.amount >= 0.0);
    println!("transactions have positive amounts: {}", check);
    let check = transactions.iter().any(|t| t.is_refund);
    println!("ANY transaction is a refund {}", check);

    //     4. Transform and Collect
    //   - Create a list of just the transaction IDs for refunds
    //   - Use: .filter(), .map(), .collect()

    let txs = transactions
        .iter()
        .filter(|t| t.is_refund)
        .map(|t| t.id)
        .collect::<Vec<_>>();
    println!("txs : {:?}", txs);

    //     5. Count
    //   - Count how many transactions are in the "Entertainment" category
    //   - Use: .filter(), .count()
    let ent_count = transactions
        .iter()
        .filter(|t| t.category == "Entertainment".to_string())
        .count();

    println!(
        "transactions are in the Entertainment category : {}",
        ent_count
    );

    //     6. Partition
    //   - Split transactions into two groups: refunds and non-refunds
    //   - Use: .partition()
    let partition = transactions.iter().partition::<Vec<_>, _>(|t| t.is_refund);
    println!("Partition {:?}", partition);

    //   7. Take and Skip
    //   - Get the first 5 transactions, then skip the next 3, then take the rest
    //   - Use: .take(), .skip(), .collect()

    let take_and_skip = transactions.iter().take(5).skip(3).collect::<Vec<_>>();
    println!("take and skip : {:?}", take_and_skip);

    //      8. Enumerate
    //   - Print each transaction with its index (0-based)
    //   - Use: .enumerate(), .for_each()

    transactions
        .iter()
        .enumerate()
        .for_each(|(index, tx)| println!("Index {}. Tx {:?}", index, tx));

    //       9. Chain Iterators
    //   - Combine two separate transaction lists into one
    //   - Use: .chain()

    let combine = transactions.iter().chain(take_and_skip).collect::<Vec<_>>();
    println!("combine : {:?}", combine);

    //      10. Fold (Advanced)
    //   - Calculate the net total (regular transactions minus refunds)
    //   - Use: .fold()

    let net = transactions.iter().fold(0.0, |acc, el| {
        if el.is_refund {
            acc - el.amount
        } else {
            acc + el.amount
        }
    });
    println!("Net : {}", net);
}

#[derive(Debug, Clone)]
struct Transaction {
    id: u32,
    amount: f64,
    category: String,
    is_refund: bool,
}
