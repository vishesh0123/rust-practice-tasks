use std::collections::HashMap;

// Task: Company Organization with Nested HashMap and Vector
//
// This task demonstrates:
// - Creating nested data structures: HashMap<String, Vec<T>>
// - Using or_insert() to initialize Vec entries before pushing
// - Querying nested collections safely with get()
// - Organizing data hierarchically (departments containing employees)
// - Calculating statistics across nested structures (average salary by department)
// - Listing all keys from a HashMap
// - Removing entire nested collections (departments)
// - Counting elements across multiple collections
// - Using Option<T> for safe nested data access
//
// Key Learning: Nested collections like HashMap<K, Vec<V>> are powerful for organizing hierarchical data, combining fast key lookup with ordered value sequences, and the entry API makes initialization of empty collections ergonomic.

fn main() {
    let e1 = Employee {
        name: "Sally".to_string(),
        salary: 1000,
    };
    let e2 = Employee {
        name: "Amir".to_string(),
        salary: 100000,
    };
    let e3 = Employee {
        name: "Bob".to_string(),
        salary: 50000,
    };
    let mut company = Company::new();
    company.add_employee("Engineering".to_string(), e1);
    company.add_employee("Sales".to_string(), e2);
    company.add_employee("Engineering".to_string(), e3);
    company.print_company();
    println!("all depts {:?}", company.list_all_departments());
    println!("Engg Dept {:?}", company.get_department("Engineering"));
    println!("Sales Dept {:?}", company.get_department("Sales"));
    println!(
        "Avg salary Engg: {:?}",
        company.average_salary_by_dept("Engineering")
    );
    println!(
        "Avg salary Sales: {:?}",
        company.average_salary_by_dept("Sales")
    );
    println!("Total Employee {}", company.total_employees());
}

#[derive(Debug, Default)]
struct Employee {
    name: String,
    salary: u32,
}

#[derive(Debug, Default)]
struct Company {
    departments: HashMap<String, Vec<Employee>>,
}

impl Company {
    fn new() -> Self {
        Self {
            departments: HashMap::new(),
        }
    }
    fn add_employee(&mut self, dept: String, employee: Employee) {
        self.departments
            .entry(dept)
            .or_insert(Vec::new())
            .push(employee);
    }
    fn get_department(&self, dept: &str) -> Option<&Vec<Employee>> {
        self.departments.get(dept)
    }
    fn get_employee_count(&self, dept: &str) -> usize {
        let d = self.departments.get(dept);
        if d.is_none() {
            return 0;
        }
        d.unwrap().len()
    }
    fn total_employees(&self) -> usize {
        let mut total = 0;
        for (_, v) in &self.departments {
            total += v.len()
        }
        total
    }
    fn average_salary_by_dept(&self, dept: &str) -> Option<f64> {
        let d = self.departments.get(dept);
        if d.is_none() {
            return None;
        }
        let len = d.unwrap().len();
        let mut total = 0;
        for i in d.unwrap() {
            total += i.salary
        }
        Some(total as f64 / len as f64)
    }
    fn list_all_departments(&self) -> Vec<String> {
        let mut new: Vec<String> = Vec::new();
        for (k, _) in &self.departments {
            new.push(k.clone());
        }
        new
    }
    fn remove_department(&mut self, dept: &str) -> Option<Vec<Employee>> {
        self.departments.remove(dept)
    }

    fn print_company(&self) {
        println!("{:?}", self);
    }
}
