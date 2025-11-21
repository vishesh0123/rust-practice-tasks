// Task: Message Passing with MPSC Channels
//
// This task demonstrates:
// - Creating MPSC (Multi-Producer, Single-Consumer) channels for thread communication
// - Sending messages between threads with tx.send()
// - Receiving messages from channels with iterator pattern (for msg in rx)
// - Cloning transmitters to enable multiple producer threads
// - Understanding ownership transfer during send operations
// - Properly dropping transmitter to signal channel closure
//
// Key Learning: MPSC channels provide a safe mechanism for thread communication where multiple threads can send messages to a single receiver without shared mutable state. Dropping all transmitters signals channel closure and ends the receiver loop.

use std::{sync::mpsc, thread, time::Duration};

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let msgs = vec![
            "Message 1".to_string(),
            "Message 2".to_string(),
            "Message 3".to_string(),
            "Message 4".to_string(),
            "Message 5".to_string(),
        ];
        for i in msgs {
            tx.send(i).unwrap(); // here send takes ownership of i so we cant use i furthur
            thread::sleep(Duration::from_millis(500));
        }
    });

    for msg in rx {
        println!("Received: {}", msg);
    }

    println!("\n\n\n");
    let (tx, rx) = mpsc::channel();

    let tx1 = tx.clone();
    let tx2 = tx.clone();
    let tx3 = tx.clone();
    thread::spawn(move || {
        let msgs = vec![
            "Message 1".to_string(),
            "Message 2".to_string(),
            "Message 3".to_string(),
        ];
        for i in msgs {
            tx1.send(i).unwrap(); // here send takes ownership of i so we cant use i furthur
            thread::sleep(Duration::from_millis(500));
        }
    });

    thread::spawn(move || {
        let msgs = vec![
            "Message 4".to_string(),
            "Message 5".to_string(),
            "Message 6".to_string(),
        ];
        for i in msgs {
            tx2.send(i).unwrap(); // here send takes ownership of i so we cant use i furthur
            thread::sleep(Duration::from_millis(500));
        }
    });

    thread::spawn(move || {
        let msgs = vec![
            "Message 7".to_string(),
            "Message 8".to_string(),
            "Message 9".to_string(),
        ];
        for i in msgs {
            tx3.send(i).unwrap(); // here send takes ownership of i so we cant use i furthur
            thread::sleep(Duration::from_millis(500));
        }
    });
    drop(tx); // if we dont drop this channel will stay open even if all 3 threads tx are dropped.

    for msg in rx {
        println!("Received: {}", msg);
    }
    println!("Channel closed, all messages received");
}
