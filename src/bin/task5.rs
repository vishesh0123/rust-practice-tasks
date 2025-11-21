// Task: Build an immutable MessageQueue demonstrating ownership transfer and Drop order
//
// This task explores:
// - Immutable data structures that return new instances instead of mutating
// - How ownership transfer works with chained method calls
// - The order in which Drop is called for nested and sequential values
// - Cloning for creating new instances while consuming old ones
// - Tracking when values are dropped through the Drop trait
//
// Key Learning: Observing drop order helps understand Rust's ownership system.
// Each method call consumes self and returns a new instance, causing the old
// instance to be dropped immediately.

#[derive(Clone, Debug)]
struct Message {
    id: u32,
    content: String,
}

impl Drop for Message {
    fn drop(&mut self) {
        println!(
            "Dropping msg with id  {} and message {}",
            self.id, self.content
        );
    }
}

#[derive(Debug)]
struct MessageQueue {
    messages: Vec<Message>,
}

impl Drop for MessageQueue {
    fn drop(&mut self) {
        println!("MessageQueue Dropped");
    }
}

impl MessageQueue {
    fn push(self, message: Message) -> Self {
        let mut new = MessageQueue {
            messages: self.messages.clone(),
        };
        println!(
            "pushed message with id {} and message {}",
            message.id, message.content
        );
        new.messages.push(message);

        new
    }
    fn pop(self) -> (Option<Message>, Self) {
        let mut new = MessageQueue {
            messages: self.messages.clone(),
        };
        let popped = new.messages.pop();
        (popped, new)
    }
    fn new() -> MessageQueue {
        MessageQueue {
            messages: Vec::new(),
        }
    }
}

fn main() {
    let queue = MessageQueue::new();
    let m1 = Message {
        id: 1,
        content: "M1".to_string(),
    };
    let m2 = Message {
        id: 2,
        content: "M2".to_string(),
    };
    let m3 = Message {
        id: 3,
        content: "M3".to_string(),
    };

    let updated = queue
        .push(m1) // here m1 get consumed by push
        .push(m2) // here m2 get consumed by push also previous queue dropped - m1 dropped
        .pop()
        .1 // here previous queue dropped. m1,m2 dropped.
        .push(m3); // here previous queue dropped so m1 dropped again

    // here m2 dropped again as its returned by pop() and its out of scope now or unused.

    println!("updated queue {:?}", updated); // will show m1 and m3
    // println!("old queue {:?}", queue); this will give error as queue moved
    // m1,m2,m3 not accessible here as moved
    // updated queue will be dropped here so m1,m3 dropped here.
}
