// Task: Option<T> Enum - Handling Success and Absence
//
// This task demonstrates:
// - The Option<T> enum for representing values that may or may not exist
// - The Some(T) variant for holding a value and None variant for absence
// - Using Option as a return type for functions that might fail
// - Pattern matching on Option variants
// - Chaining operations on Option values
// - Why Rust uses Option<T> instead of null/nil
//
// Key Learning: Option<T> is a built-in enum that eliminates null pointer errors by forcing you to explicitly handle the possibility of a missing value at compile time.

fn main() {
    println!(" 2 / 2 : {:?}", safe_divide(2.0, 2.0));
    println!(" 2 / 0 : {:?}", safe_divide(2.0, 0.0));

    let five_by_four = safe_divide(5.0, 4.0);
    let plus_10 = add_ten(five_by_four);
    println!(" 5 / 4 + 10 : {:?}", plus_10);

    // println!("Some(5) + 10: {}", Some(5) + 10); // this will fail
}

fn safe_divide(numerator: f64, denominator: f64) -> Option<f64> {
    if denominator == 0.0 {
        return None;
    }
    Some(numerator / denominator)
}

fn process_result(result: Option<f64>) -> String {
    match result {
        Some(res) => format!("result is {res}"),
        None => format!("None"),
    }
}

fn add_ten(value: Option<f64>) -> Option<f64> {
    match value {
        Some(val) => Some(val + 10.0),
        None => None,
    }
}

fn unwrap_or_default(value: Option<i32>) -> i32 {
    match value {
        Some(val) => val,
        None => 0,
    }
}
