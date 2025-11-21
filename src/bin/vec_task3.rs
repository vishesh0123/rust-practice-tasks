// Task: Database Records with Nested Vectors and Enums
//
// This task demonstrates:
// - Using nested vectors (Vec<Vec<T>>) to represent 2D data structures
// - Working with enums to store heterogeneous data (multiple types in same collection)
// - Accessing and validating nested vector elements safely with get()
// - Pattern matching with enums to process different data types
// - Building more complex data structures combining collections and algebraic types
// - Practical application: simulating a database table with typed columns
//
// Key Learning: Nested collections combined with enums enable modeling complex, type-safe data structures like databases where each cell can hold different types of values.

fn main() {
    let mut db = Database::new();
    let v1 = vec![
        Value::Integer(1),
        Value::Text("Alice".to_string()),
        Value::Float(99.5),
        Value::Boolean(true),
    ];
    let v2 = vec![
        Value::Integer(2),
        Value::Text("Bob".to_string()),
        Value::Float(87.3),
        Value::Boolean(false),
    ];
    let v3 = vec![
        Value::Integer(3),
        Value::Text("Carol".to_string()),
        Value::Float(95.0),
        Value::Boolean(true),
    ];
    db.add_row(v1);
    db.add_row(v2);
    db.add_row(v3);
    db.print_table();
    println!("sum of integers in col 0 {}", db.sum_integers_in_column(0));
    println!("Cell: row 2 col 1 {:?}", db.get_cell(2, 1));
}

#[derive(Debug)]
enum Value {
    Integer(i32),
    Float(f64),
    Text(String),
    Boolean(bool),
}

struct Database {
    records: Vec<Vec<Value>>,
}

impl Database {
    fn new() -> Self {
        Self {
            records: Vec::new(),
        }
    }
    fn add_row(&mut self, row: Vec<Value>) {
        self.records.push(row);
    }
    fn get_cell(&self, row: usize, col: usize) -> Option<&Value> {
        let row = self.records.get(row);
        if row.is_none() {
            return None;
        }
        let col = row.unwrap().get(col);
        if col.is_none() {
            return None;
        }
        Some(col.unwrap())
    }
    fn print_table(&self) {
        for i in &self.records {
            println!("{:?}\n", i);
        }
    }
    fn sum_integers_in_column(&self, col: usize) -> i32 {
        let mut sum = 0;
        for i in &self.records {
            let data = i.get(col);
            if data.is_some() {
                if let Value::Integer(num) = data.unwrap() {
                    sum += num;
                }
            }
        }
        sum
    }
}
