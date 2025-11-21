fn main() {
    let s = String::from("hello");
    let mut lazy_value = Lazy::new(|| {
        println!("Computing expensive value...");
        s.len() * 1337
    });

    println!("Lazy value created, but not computed yet");

    let val1 = lazy_value.get(); // Should print "Computing..."
    println!("First access: {}", val1);

    let val2 = lazy_value.get(); // Should NOT print "Computing..."
    println!("Second access: {}", val2);
}

struct Lazy<T, F> {
    compute: Option<F>,
    value: Option<T>,
}

impl<T, F> Lazy<T, F>
where
    F: FnOnce() -> T,
{
    fn new(compute: F) -> Self {
        Self {
            compute: Some(compute),
            value: None,
        }
    }

    fn get(&mut self) -> &T {
        if self.value.is_none() {
            let f = self.compute.take().unwrap();
            self.value = Some(f())
        }
        &self.value.as_ref().unwrap()
    }
}
