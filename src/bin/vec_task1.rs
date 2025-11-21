// Task: Shopping Cart Management with Vectors
//
// This task demonstrates:
// - Creating and initializing vectors using Vec::new()
// - Using push() to add elements to vectors
// - Accessing vector elements via indexing and the get() method
// - Iterating over vectors with references
// - Using pop() to remove and retrieve the last element
// - Comparing safe (get) vs unsafe (indexing) access patterns
//
// Key Learning: Vectors are mutable collections that support both indexed access and safe retrieval via get(), which returns Option<T> to handle out-of-bounds cases gracefully.

fn main() {
    let mut cart = ShoppingCart::new();
    cart.add_item("mango".to_string(), 5.0);
    cart.add_item("banana".to_string(), 2.0);
    cart.add_item("apple".to_string(), 3.0);
    cart.add_item("orange".to_string(), 4.0);
    cart.add_item("grape".to_string(), 6.0);
    cart.print_cart();
    let zero = &cart.items[0];
    println!("0th index (using indexing) {}", zero);
    let zero = cart.items.get(0).unwrap();
    println!("0th index (using get) {}", zero);

    //let fail = cart.items.get(11).unwrap(); // will fail
    cart.remove_last();
    cart.print_cart();
}

#[derive(Debug)]
struct ShoppingCart {
    items: Vec<String>,
    prices: Vec<f64>,
}

impl ShoppingCart {
    fn new() -> Self {
        Self {
            items: Vec::new(),
            prices: Vec::new(),
        }
    }
    fn add_item(&mut self, item: String, price: f64) {
        self.items.push(item);
        self.prices.push(price);
    }
    fn get_item(&self, index: usize) -> Option<&String> {
        self.items.get(index)
    }
    fn get_total(&self) -> f64 {
        let mut sum = 0.0;
        for i in &self.prices {
            sum += i;
        }
        sum
    }
    fn remove_last(&mut self) -> Option<(String, f64)> {
        let popped = self.items.pop();
        if popped.is_none() {
            return None;
        }
        Some((popped.unwrap(), self.prices.pop().unwrap()))
    }

    fn print_cart(&self) {
        println!("{:?}\n Total: {}", self, self.get_total());
    }
}
