// Task: Implementing a Custom Future
//
// This task demonstrates:
// - Implementing the Future trait from scratch
// - Understanding Poll, Context, and waker mechanics
// - Using Pin for memory safety in custom futures
// - Waking futures to resume execution
// - Building a custom time-based delay future
//
// Key Learning: The Future trait's poll method uses wakers and the Poll enum to enable
// the runtime to efficiently manage thousands of concurrent tasks with minimal overhead.

use std::{
    pin::Pin,
    task::{Context, Poll},
    time::{Duration, Instant},
};

fn main() {
    trpl::run(async {
        let delay = Delay::new(Duration::from_secs(2));
        let start = Instant::now();
        delay.await;
        let end = start.elapsed().as_millis();
        println!("Delay completed! Time Taken : {} ms", end);
    })
}

struct Delay {
    duration: Duration,
    start: Option<Instant>,
}

impl Delay {
    fn new(duration: Duration) -> Self {
        Self {
            duration,
            start: None,
        }
    }
}

impl Future for Delay {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.start.is_none() {
            self.as_mut().start = Some(Instant::now());
            cx.waker().wake_by_ref();
            return Poll::Pending;
        } else {
            if self.start.unwrap().elapsed() >= self.duration {
                return Poll::Ready(());
            } else {
                cx.waker().wake_by_ref();
                return Poll::Pending;
            }
        }
    }
}
