// Task: Lazy Evaluation Pattern with Closures
//
// This task demonstrates:
// - Implementing lazy evaluation by deferring computation using closures
// - Using FnOnce closures to store expensive computations
// - Using Option and take() to consume a closure exactly once
// - Memoization: caching computed values to avoid recomputation on subsequent calls
// - Generic struct design for storing both the computation and its result
//
// Key Learning: Lazy evaluation with closures allows you to defer expensive computations
// until needed and cache results, improving performance by eliminating redundant calculations.

fn main() {
    let s = String::from("hello");
    let mut lazy_value = Lazy::new(|| {
        println!("Computing expensive value...");
        s.len() * 1337
    });

    println!("Lazy value created, but not computed yet");

    let val1 = lazy_value.get(); // Should print "Computing..."
    println!("First access: {}", val1);

    let val2 = lazy_value.get(); // Should NOT print "Computing..."
    println!("Second access: {}", val2);
}

struct Lazy<T, F> {
    compute: Option<F>,
    value: Option<T>,
}

impl<T, F> Lazy<T, F>
where
    F: FnOnce() -> T,
{
    fn new(compute: F) -> Self {
        Self {
            compute: Some(compute),
            value: None,
        }
    }

    fn get(&mut self) -> &T {
        if self.value.is_none() {
            let f = self.compute.take().unwrap();
            self.value = Some(f())
        }
        &self.value.as_ref().unwrap()
    }
}
