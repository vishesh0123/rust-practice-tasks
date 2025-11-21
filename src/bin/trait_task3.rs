// Task: Multiple Trait Bounds and Trait Composition
//
// This task demonstrates:
// - Implementing multiple traits for a single type (Product and Package both implement Measurable, Identifiable, and Loggable)
// - Using multiple trait bounds in generic functions (T: Trait1 + Trait2 + Trait3)
// - Using where clause syntax for complex trait bounds
// - Generic functions with multiple type parameters having different trait bounds
// - Default trait implementations that can be selectively overridden
//
// Key Learning: Traits can be combined to require multiple behaviors in a single type, and the 'where' clause provides readable syntax for expressing complex trait constraints. Multiple trait bounds compose constraints effectively for flexible polymorphic code.

use std::{cmp::Ordering, f64::NAN};

fn main() {
    let product1 = Product {
        id: "P001".to_string(),
        name: "Laptop".to_string(),
        price: 1200.0,
        weight: 2.5,
    };
    let product2 = Product {
        id: "P002".to_string(),
        name: "Smartphone".to_string(),
        price: 800.0,
        weight: 0.3,
    };
    let product3 = Product {
        id: "P003".to_string(),
        name: "Tablet".to_string(),
        price: 500.0,
        weight: 0.5,
    };

    let package1 = Package {
        tracking_id: "PKG001".to_string(),
        dimensions: (10.0, 5.0, 2.0),
    };

    process_item(&product1);

    process_item(&package1);

    let comparison1 = compare_sizes(&product1, &product2);
    println!("{}", comparison1);

    let comparison2 = compare_sizes(&product3, &package1);
    println!("{}", comparison2);

    let items = vec![product1, product2, product3];
    batch_process(&items);
}

trait Measurable {
    fn size(&self) -> f64;
}
trait Identifiable {
    fn id(&self) -> String;
}

trait Loggable {
    fn log(&self) -> String {
        format!("[LOG] Item processed")
    }
}

struct Product {
    id: String,
    name: String,
    price: f64,
    weight: f64,
}

impl Measurable for Product {
    fn size(&self) -> f64 {
        self.weight
    }
}
impl Identifiable for Product {
    fn id(&self) -> String {
        self.id.clone()
    }
}
impl Loggable for Product {
    fn log(&self) -> String {
        format!("[LOG] Product {} processed", self.name)
    }
}

struct Package {
    tracking_id: String,
    dimensions: (f64, f64, f64), // length, width, height
}

impl Measurable for Package {
    fn size(&self) -> f64 {
        self.dimensions.0 * self.dimensions.1 * self.dimensions.2
    }
}
impl Identifiable for Package {
    fn id(&self) -> String {
        self.tracking_id.clone()
    }
}
impl Loggable for Package {}

fn process_item<T>(item: &T)
where
    T: Measurable + Identifiable + Loggable,
{
    println!("{}. {}. {}", item.id(), item.size(), item.log())
}

fn compare_sizes<T, U>(item1: &T, item2: &U) -> String
where
    T: Measurable + Identifiable,
    U: Measurable + Identifiable,
{
    let item1_size = item1.size();
    let item2_size = item2.size();
    if item1_size == NAN || item2_size == NAN {
        return "error".to_string();
    }
    match item1_size.partial_cmp(&item2_size).unwrap() {
        Ordering::Equal => {
            format!(
                "item with id {} is larger with size {}",
                item1.id(),
                item1_size
            )
        }
        Ordering::Greater => {
            format!(
                "item with id {} is larger with size {}",
                item1.id(),
                item1_size
            )
        }
        Ordering::Less => {
            format!(
                "item with id {} is larger with size {}",
                item2.id(),
                item2_size
            )
        }
    }
}

fn batch_process<T>(items: &[T])
where
    T: Measurable + Identifiable + Loggable,
{
    let count = items.len();
    let mut total_size = 0.0;
    let mut logs = Vec::new();
    for i in items.iter() {
        total_size += i.size();
        logs.push(i.log());
    }
    println!(
        "Total Count {}\nTotal Size {}\nLogss {:?}",
        count, total_size, logs
    );
}
