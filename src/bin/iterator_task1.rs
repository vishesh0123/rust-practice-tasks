// Task: Custom Iterator with Step Support
//
// This task demonstrates:
// - Implementing the Iterator trait for custom types
// - Creating a custom range iterator that supports custom step sizes
// - Handling both forward and backward iteration
// - Chaining iterator methods like map() and sum()
//
// Key Learning: Custom iterators let you create domain-specific iteration patterns that integrate seamlessly with Rust's iterator ecosystem, enabling functional programming styles for your own types.

fn main() {
    // Forward iteration with step
    let range = StepRange::new(0, 10, 3);
    let values: Vec<_> = range.collect();
    println!("{:?}", values); // [0, 3, 6, 9]

    // Backward iteration
    let range = StepRange::new(10, 0, -2);
    let values: Vec<_> = range.collect();
    println!("{:?}", values); // [10, 8, 6, 4, 2 ,0]

    let range = StepRange::new(10, -10, -2);
    let values: Vec<_> = range.collect();
    println!("{:?}", values); // [10, 8, 6, 4, 2, 0, -2, -4, -6, -8, -10]

    // Using iterator methods
    let sum: i32 = StepRange::new(1, 10, 2)
        .map(|x| x * x) // Square each value
        .sum();
    println!("Sum of squares: {}", sum); // 1 + 9 + 25 + 49 + 81 = 165
}
struct StepRange {
    current: i32,
    end: i32,
    step: i32,
}

impl StepRange {
    fn new(start: i32, end: i32, step: i32) -> Self {
        if step >= 0 && start > end {
            panic!("start > end in positive step")
        }
        if step < 0 && start < end {
            panic!("start < end in negative step")
        }
        Self {
            current: start,
            end,
            step,
        }
    }
}

impl Iterator for StepRange {
    type Item = i32;
    fn next(&mut self) -> Option<Self::Item> {
        if self.step >= 0 && self.current > self.end {
            return None;
        }
        if self.step < 0 && self.current < self.end {
            return None;
        }
        let cache_current = self.current;
        self.current += self.step;
        Some(cache_current)
    }
}
