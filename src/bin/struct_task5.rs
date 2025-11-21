// Task: Complex Struct Composition with Collection Management
//
// This task demonstrates:
// - Composing structs with nested data (Order contains OrderItems)
// - Managing vectors of structs within methods
// - Cloning values to work with ownership constraints
// - Implementing complex business logic with multiple state changes
// - Using Result<T, E> for fallible operations
// - Iterating and mutating collections within methods
//
// Key Learning: Complex applications often use struct composition to model real-world entities with relationships. Managing nested collections and understanding when to clone data are important for building larger Rust applications with proper ownership semantics.

use std::ops::Not;

fn main() {
    let p1 = Product {
        id: 1,
        name: "Laptop".to_string(),
        price: 1000.0,
    };
    let p2 = Product {
        id: 2,
        name: "Mouse".to_string(),
        price: 50.0,
    };
    let p3 = Product {
        id: 3,
        name: "Keyboard".to_string(),
        price: 80.0,
    };
    let p4 = Product {
        id: 4,
        name: "Monitor".to_string(),
        price: 300.0,
    };

    let mut order = Order::new("1234".to_string(), "John".to_string());
    order.add_item(p1, 5);
    order.add_item(p2, 8);
    order.add_item(p3.clone(), 18);
    order.print_order();
    println!("Total {}", order.total());
    order.remove_item(p3.id).unwrap();
    println!("After Removing p3 . Total {}", order.total());
    order.print_order();
    order.apply_discount(5.0);
    order.print_order();
    println!("Total {}", order.total());
}

#[derive(Debug, Clone)]
struct Product {
    id: u32,
    name: String,
    price: f64,
}

#[derive(Debug)]
struct OrderItem {
    product: Product,
    quantity: u32,
}

impl OrderItem {
    fn total_price(&self) -> f64 {
        self.product.price * self.quantity as f64
    }
}

#[derive(Debug)]
struct Order {
    order_id: String,
    items: Vec<OrderItem>,
    customer_name: String,
}

impl Order {
    fn new(order_id: String, customer_name: String) -> Self {
        Self {
            order_id,
            items: Vec::new(),
            customer_name,
        }
    }

    fn add_item(&mut self, product: Product, quantity: u32) {
        // check if product with same id exits
        let mut exists = false;
        for i in self.items.iter_mut() {
            if i.product.id == product.id {
                exists = true;
                i.quantity += quantity
            }
        }
        if exists.not() {
            self.items.push(OrderItem { product, quantity });
        }
    }
    fn remove_item(&mut self, product_id: u32) -> Result<(), String> {
        // check if item exits
        let mut exists = false;
        let mut index = 0;
        for (idx, i) in self.items.iter_mut().enumerate() {
            if i.product.id == product_id {
                exists = true;
                index = idx;
            }
        }
        if exists.not() {
            return Err("product does not exist".to_string());
        }
        self.items.remove(index);

        Ok(())
    }
    fn total(&self) -> f64 {
        let mut total = 0.0;
        for i in self.items.iter() {
            total += i.total_price();
        }
        total
    }
    fn item_count(&self) -> usize {
        self.items.len()
    }
    fn apply_discount(&mut self, percent: f64) {
        for i in self.items.iter_mut() {
            i.product.price -= i.product.price * percent / 100.0;
        }
    }

    fn print_order(&self) {
        println!("{:?}", self);
    }
}
