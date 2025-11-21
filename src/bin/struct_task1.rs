// Task: Product Struct with Methods and Struct Update Syntax
//
// This task demonstrates:
// - Defining structs with multiple fields of different types
// - Associated functions (constructor pattern) for struct initialization
// - Instance methods with mutable and immutable self references
// - Struct update syntax (..) to copy fields from another instance
// - Deriving and using the Debug trait
//
// Key Learning: Structs are used to group related data together, and associated functions/methods provide behavior for that data. The struct update syntax allows you to create new instances by reusing fields from existing ones.

use std::ops::Sub;

fn main() {
    let mut p1 = Product::build_product(1, "mango".to_string(), 35.000);
    let p2 = Product::build_product(2, "banana".to_string(), 56.23);
    p1.print_product();
    p2.print_product();
    p1.apply_discount(5.0); // 5%
    println!("Applied 5% dicount to p1");
    p1.print_product();
    let p3 = Product {
        id: 3,
        name: "chikoo".to_string(),
        ..p1
    };
    p1.print_product();
    p2.print_product();
    p3.print_product();
}
#[derive(Debug)]
struct Product {
    id: u32,
    name: String,
    price: f64,
    in_stock: bool,
}

impl Product {
    fn build_product(id: u32, name: String, price: f64) -> Self {
        Self {
            id,
            name,
            price,
            in_stock: true,
        }
    }

    fn apply_discount(&mut self, discount_percent: f64) {
        self.price = self.price.sub(self.price * discount_percent / 100.0);
    }

    fn print_product(&self) {
        println!("{:?}", self);
    }
}
