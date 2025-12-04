// Task: Encapsulation and Data Abstraction
//
// This task demonstrates:
// - Encapsulation by hiding internal data structure (list and average fields are private)
// - Maintaining invariants by controlling access through public methods only
// - Optimizing expensive operations (caching the average instead of recalculating)
// - Providing a clean public interface while protecting implementation details
//
// Key Learning: Encapsulation in Rust allows you to hide implementation details and maintain
// data invariants by exposing only necessary methods, enabling optimizations without breaking
// the public API.

fn main() {
    let mut c = AveragedCollection::new();
    c.add(10);
    c.print_average();
    c.add(20);
    c.print_average();
    c.add(30);
    c.print_average();
    c.add(40);
    c.print_average();
    c.add(50);
    c.print_average();
    c.remove();
    c.print_average();
    c.remove();
    c.print_average();
    c.remove();
    c.print_average();
    c.remove();
    c.print_average();
    c.remove();
    c.print_average();
}

pub struct AveragedCollection {
    list: Vec<i32>,
    average: f64,
}

impl AveragedCollection {
    fn new() -> Self {
        Self {
            list: Vec::new(),
            average: 0.0,
        }
    }

    // this way we dont need to iterate through loop to calculate sum every time
    // to calculate average
    fn add(&mut self, value: i32) {
        let current_len = self.list.len() as f64;
        if current_len == 0.0 {
            self.average = value as f64;
        } else {
            let temp = self.average + (value as f64 / current_len);
            self.average = temp * (current_len) / (current_len + 1.0);
        }
        self.list.push(value);
    }

    fn remove(&mut self) -> Option<i32> {
        let Some(last) = self.list.pop() else {
            return None;
        };

        let current_len = self.list.len() as f64 + 1.0; // adding 1 as last element is already popped
        if current_len == 1.0 {
            self.average = 0.0;
        } else {
            let temp = self.average - (last as f64 / current_len);
            self.average = (temp * current_len) / (current_len - 1.0);
        }

        Some(last)
    }

    fn average(&self) -> f64 {
        self.average
    }

    fn len(&self) -> usize {
        self.list.len()
    }

    fn print_average(&self) {
        println!("Collection: {:?}\nAverage: {}", self.list, self.average);
    }
}
