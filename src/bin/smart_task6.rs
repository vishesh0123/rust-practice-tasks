fn main() {
    let func = || {
        println!("Computing factorial of 10...");
        3628800
    };
    let mut lazy = Lazy::new(func);
    println!("Is initialized: {}", lazy.is_initialized());
    lazy.force();
    println!("Is initialized: {}", lazy.is_initialized());
    println!("Forced value: {}", lazy.force());
    println!("Forced again: {}", lazy.force());
    println!("Get value: {:?}", lazy.get());
    let mut lazy1 = Lazy::new(func);
}

struct Lazy<T, F> {
    value: Option<Box<T>>,
    initializer: Option<F>,
    access_count: *mut usize,
}

impl<T, F> Drop for Lazy<T, F> {
    fn drop(&mut self) {
        unsafe {
            println!(
                "Dropping Lazy Computed={} ,accesss={}",
                self.value.is_some(),
                *self.access_count
            );

            drop(Box::from_raw(self.access_count));
        }
    }
}

impl<T, F> Lazy<T, F>
where
    F: FnOnce() -> T,
{
    fn new(f: F) -> Self {
        Self {
            value: None,
            initializer: Some(f),
            access_count: Box::into_raw(Box::new(0)),
        }
    }

    fn force(&mut self) -> &T {
        if self.value.is_none() {
            if let Some(func) = self.initializer.take() {
                self.value = Some(Box::new(func()))
            }
        }
        unsafe { *self.access_count += 1 }
        self.value.as_ref().unwrap()
    }

    fn get(&self) -> Option<&T> {
        if self.value.is_some() {
            unsafe { *self.access_count += 1 }
        }
        self.value.as_ref().map(|val| &**val)
    }

    fn is_initialized(&self) -> bool {
        if self.value.is_some() { true } else { false }
    }
}
