use std::collections::HashMap;

// Task: Grade Tracker with HashMap Key-Value Storage
//
// This task demonstrates:
// - Creating and initializing HashMap structures
// - Using entry().or_insert() for conditional insertion without overwriting
// - Retrieving values with get() and handling Option<T> returns
// - Updating existing entries with insert()
// - Removing entries from the HashMap
// - Iterating over key-value pairs with references
// - Calculating aggregates (average) over HashMap values
// - Understanding ownership implications when adding String keys to HashMap
//
// Key Learning: HashMaps provide O(1) average-case lookup and allow safe insertion with or_insert() to avoid overwriting existing entries, while iteration provides access to borrowed references.

fn main() {
    let mut gt = GradeTracker::new();
    gt.add_grade("Vishesh".to_string(), 5);
    gt.add_grade("Jogn".to_string(), 50);
    gt.add_grade("Rogan".to_string(), 51);
    gt.add_grade("Sam".to_string(), 55);
    gt.add_grade("Joe".to_string(), 58);
    gt.print_all();

    println!("Get a grade for Joe {:?}", gt.get_grade("Joe"));
    println!("Get a grade for unknown {:?}", gt.get_grade("Unknown"));
    gt.update_grade("Joe", 100);
    gt.remove_student("Sam");
    println!("Average grade {}", gt.average_grade());
    gt.print_all();

    // let name = String::from("Alice");
    // grades.add_grade(name, 95);
    // println!("{}", name);  // ❌ Error: name was moved
}

struct GradeTracker {
    grades: HashMap<String, i32>,
}

impl GradeTracker {
    fn new() -> Self {
        Self {
            grades: HashMap::new(),
        }
    }
    fn add_grade(&mut self, name: String, grade: i32) {
        self.grades.entry(name).or_insert(grade);
    }
    fn get_grade(&self, name: &str) -> Option<i32> {
        self.grades.get(&name.to_string()).copied()
    }
    fn update_grade(&mut self, name: &str, new_grade: i32) -> bool {
        if self.grades.insert(name.to_string(), new_grade).is_none() {
            return false;
        }
        true
    }
    fn remove_student(&mut self, name: &str) -> Option<i32> {
        self.grades.remove(&name.to_string())
    }
    fn average_grade(&self) -> f64 {
        let len = self.grades.len();
        let mut sum = 0;
        for (_, v) in &self.grades {
            sum += *v;
        }
        sum as f64 / len as f64
    }
    fn print_all(&self) {
        println!("{:?}", self.grades);
    }
}
