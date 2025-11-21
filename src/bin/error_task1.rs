// Task: Basic Result Type Handling with Match, Unwrap, and Expect
//
// This task demonstrates:
// - Using Result<T, E> to represent fallible computations
// - Pattern matching on Result variants (Ok and Err)
// - The unwrap() method to extract values or panic
// - The expect() method to provide custom panic messages
// - Creating functions that return Result types
//
// Key Learning: Result is Rust's idiomatic way to handle errors. You can match on Results,
// use unwrap() for quick prototyping (will panic on Err), or use expect() for better error messages.

fn main() {
    let a = SafeCalculator::divide(8, 5);
    match a {
        Ok(res) => {
            println!("Division Success , result {}", res)
        }
        Err(err) => {
            println!("Div Error {}", err)
        }
    }
    let b = SafeCalculator::divide(10, 2).unwrap();
    println!("10 / 2 via unwrap {}", b);

    // this will fail
    let c = SafeCalculator::parse_number("lk").expect("Not a number");
}

struct SafeCalculator {}

impl SafeCalculator {
    fn divide(a: i32, b: i32) -> Result<i32, String> {
        if b == 0 {
            return Err("Division by zero".to_string());
        }
        Ok(a / b)
    }
    fn sqrt(n: f64) -> Result<f64, String> {
        if n < 0.0 {
            return Err("Cannot calculate square root of negative number".to_string());
        }
        Ok(n.sqrt())
    }
    fn parse_number(s: &str) -> Result<i32, String> {
        let num = s.parse::<i32>();
        if num.is_err() {
            return Err("ParseIntError".to_string());
        }
        Ok(num.unwrap())
    }
}
