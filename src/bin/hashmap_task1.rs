use std::collections::HashMap;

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
