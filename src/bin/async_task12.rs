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
