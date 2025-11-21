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
