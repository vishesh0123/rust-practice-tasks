// Task: Generic Container with Map Transformation
//
// This task demonstrates:
// - Generic struct definition (Container<T>)
// - Implementing methods for generic types
// - Using generic method parameters with trait bounds
// - Transforming generic values with map() using closures (FnOnce)
// - Converting types using generics (T -> U transformation)
//
// Key Learning: Generics enable writing flexible, reusable code that can work with any type while maintaining type safety through the compiler.

fn main() {
    let mut c = Container::new(42);
    println!("c is {}", c.get());
    c.set(56);
    println!("c is {}", c.get());
    let transformed_c = c.map(|num| num.to_string());
    println!("Transformed C : {:?}", transformed_c);
}

#[derive(Debug)]
struct Container<T> {
    value: T,
}

impl<T> Container<T> {
    fn new(value: T) -> Self {
        Self { value }
    }
    fn get(&self) -> &T {
        &self.value
    }
    fn set(&mut self, value: T) {
        self.value = value;
    }
    fn map<U, F>(self, f: F) -> Container<U>
    where
        F: FnOnce(T) -> U,
    {
        // I tried to do this initially but it didnt work may be because it is
        // considering Self as generic over T here so in value its expecting T
        // Self { value: f(self.value) }

        // following approach working
        Container::new(f(self.value))
    }
}
