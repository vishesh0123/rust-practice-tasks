// Task: Trait Inheritance and Blanket Implementations
//
// This task demonstrates:
// - Trait inheritance: creating a trait that requires another trait (Debug: Printable)
// - Default method implementations that depend on other trait methods
// - Blanket trait implementations: implementing a trait for all types that implement another trait (impl<T: Printable> ToJson for T)
// - Supertrait requirements and how derived traits enhance functionality
// - Using inherited traits in generic constraints
//
// Key Learning: Trait inheritance enables you to build hierarchy of behaviors where one trait depends on another, and blanket implementations allow you to automatically implement new traits for all existing types meeting certain criteria, reducing boilerplate and extending functionality uniformly.

fn main() {
    let person = Person {
        name: "vishesh".to_string(),
        age: 50,
    };
    let car = Car {
        model: "ALTRA".to_string(),
        year: 2021,
    };
    println!("{}", person.format());
    println!("{}", car.format());

    println!("{}", person.debug_info());
    println!("{}", car.debug_info());

    println!("{}", person.to_json());
    println!("{}", car.to_json());

    print_debug(&person);
    print_debug(&car);

    export_json(&person);
    export_json(&car);

    let vec = vec![person.clone(), Person { age: 80, ..person }];
    process_printables(&vec);
}

trait Printable {
    fn format(&self) -> String;
}

trait Debug: Printable {
    fn debug_info(&self) -> String {
        format!("[DEBUG] {}", self.format())
    }
}

#[derive(Clone)]
struct Person {
    name: String,
    age: u32,
}

struct Car {
    model: String,
    year: u32,
}

impl Printable for Person {
    fn format(&self) -> String {
        format!("Name: {}, Age: {}", self.name, self.age)
    }
}
impl Printable for Car {
    fn format(&self) -> String {
        format!("Model: {}, Year: {}", self.model, self.year)
    }
}

impl Debug for Person {}
impl Debug for Car {
    fn debug_info(&self) -> String {
        format!("[DEBUG:CAR] {} ({})", self.model, self.year)
    }
}

trait ToJson {
    fn to_json(&self) -> String;
}

impl<T: Printable> ToJson for T {
    fn to_json(&self) -> String {
        format!(r#"{{"data": "{}"}}"#, self.format())
    }
}

fn print_debug<T: Debug>(item: &T) {
    println!("{}", item.debug_info());
}

fn export_json<T: ToJson>(item: &T) -> String {
    item.to_json()
}

fn process_printables<T: Printable>(items: &[T]) {
    for i in items {
        println!("{}", i.format());
    }
}
