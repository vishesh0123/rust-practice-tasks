// Task: RefCell for interior mutability in testing
//
// This task demonstrates:
// - Interior mutability with RefCell
// - Using RefCell to mutate data without &mut
// - Mock objects in tests with RefCell
// - borrow() and borrow_mut() for runtime borrow checking
//
// Key Learning: RefCell<T> provides interior mutability, allowing mutation through an immutable reference. It enforces borrowing rules at runtime rather than compile time, enabling patterns like mutable state in immutable structs or mock objects in tests.

use std::cell::RefCell;

fn main() {}

pub trait Messenger {
    fn send(&self, msg: &str);
}

struct MockMessenger {
    messages_sent: RefCell<Vec<String>>,
}

impl Messenger for MockMessenger {
    fn send(&self, msg: &str) {
        (*self.messages_sent.borrow_mut()).push(msg.to_string());
    }
}

pub struct LimitTracker<'a, T: Messenger> {
    messenger: &'a T,
    value: usize,
    max: usize,
}

impl<'a, T> LimitTracker<'a, T>
where
    T: Messenger,
{
    fn new(messenger: &'a T, max: usize) -> Self {
        Self {
            messenger,
            value: 0,
            max,
        }
    }

    fn set_value(&mut self, value: usize) {
        self.value = value;
        let ratio = value as f64 / self.max as f64;
        if ratio >= 1.0 {
            self.messenger.send("You have used all of your limit");
        } else if ratio >= 0.9 {
            self.messenger.send("You have used 90% of your limit");
        } else if ratio >= 0.75 {
            self.messenger.send("You have used 75% of your limit");
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_full_limit() {
        let mock_msg = MockMessenger {
            messages_sent: RefCell::new(Vec::new()),
        };
        let mut lt = LimitTracker::new(&mock_msg, 100);
        lt.set_value(150);
        assert_eq!(mock_msg.messages_sent.borrow().len(), 1);
        assert_eq!(
            mock_msg.messages_sent.borrow().iter().next().unwrap(),
            "You have used all of your limit"
        );
    }

    #[test]
    fn test_90_limit() {
        let mock_msg = MockMessenger {
            messages_sent: RefCell::new(Vec::new()),
        };
        let mut lt = LimitTracker::new(&mock_msg, 100);
        lt.set_value(91);
        assert_eq!(mock_msg.messages_sent.borrow().len(), 1);
        assert_eq!(
            mock_msg.messages_sent.borrow().iter().next().unwrap(),
            "You have used 90% of your limit"
        );
    }
    #[test]
    fn test_75_limit() {
        let mock_msg = MockMessenger {
            messages_sent: RefCell::new(Vec::new()),
        };
        let mut lt = LimitTracker::new(&mock_msg, 100);
        lt.set_value(80);
        assert_eq!(mock_msg.messages_sent.borrow().len(), 1);
        assert_eq!(
            mock_msg.messages_sent.borrow().iter().next().unwrap(),
            "You have used 75% of your limit"
        );
    }

    #[test]
    #[should_panic]
    fn test_panic() {
        let mock_msg = MockMessenger {
            messages_sent: RefCell::new(Vec::new()),
        };
        let mut lt = LimitTracker::new(&mock_msg, 100);
        lt.set_value(150);
        assert_eq!(mock_msg.messages_sent.borrow().len(), 0);
    }
}
