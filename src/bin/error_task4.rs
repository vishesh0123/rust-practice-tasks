// Task: Type-Safe Validation Through Phantom Types and Invariant Guarantees
//
// This task demonstrates:
// - Using private fields to enforce construction through validated functions
// - Panic-based validation in constructors (not recommended for most cases)
// - Creating types that encode invariants (e.g., NonZeroU32, valid Temperatures)
// - Leveraging the type system to prevent invalid states at compile time
// - How private fields and public constructors ensure all values are validated
//
// Key Learning: By making fields private and only exposing validated constructors,
// you can use the type system to guarantee properties at runtime. This prevents invalid states from existing in your program.

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Temperature {
    celsius: f64, // Private field ensures all instances are constructed via our checks
}

impl Temperature {
    pub fn new(celsius: f64) -> Temperature {
        // Absolute zero in Celsius is -273.15
        if celsius < -273.15 {
            panic!("invalid temperature: {celsius}°C is below absolute zero (-273.15°C)");
        }
        Temperature { celsius }
    }

    pub fn from_fahrenheit(fahrenheit: f64) -> Temperature {
        // C = (F - 32) * 5/9
        let c = (fahrenheit - 32.0) * (5.0 / 9.0);
        Self::new(c) // Reuse validation
    }

    pub fn celsius(&self) -> f64 {
        self.celsius
    }

    pub fn fahrenheit(&self) -> f64 {
        // F = C * 9/5 + 32
        self.celsius * (9.0 / 5.0) + 32.0
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NonZeroU32 {
    value: u32, // Private to force use of constructor
}

impl NonZeroU32 {
    pub fn new(value: u32) -> NonZeroU32 {
        if value == 0 {
            panic!("NonZeroU32::new received 0, which is not allowed");
        }
        NonZeroU32 { value }
    }

    pub fn get(&self) -> u32 {
        self.value
    }
}

// Divides safely because the type guarantees a non-zero divisor.
fn safe_divide(dividend: u32, divisor: NonZeroU32) -> u32 {
    dividend / divisor.get()
}

fn main() {
    // --- Temperature usage ---
    let t1 = Temperature::new(25.0);
    let t2 = Temperature::from_fahrenheit(100.0); // ~37.777... °C

    println!("t1: {:.2}°C | {:.2}°F", t1.celsius(), t1.fahrenheit());
    println!("t2: {:.2}°C | {:.2}°F", t2.celsius(), t2.fahrenheit());

    // --- NonZeroU32 + safe_divide ---
    let five = NonZeroU32::new(5);
    let result = safe_divide(20, five);
    println!("20 / {} = {}", five.get(), result);

    // --- Examples that would panic (uncomment to see) ---
    // Temperature::new(-300.0);  // PANICS: below absolute zero
    // NonZeroU32::new(0);        // PANICS: zero is not allowed
}
