// Task: Multiple Generic Parameters and Specialized Implementations
//
// This task demonstrates:
// - Generic struct with multiple type parameters (Rectangle<T, U>)
// - Using trait bounds with multiple generic parameters
// - Type conversion with Into trait for generic types
// - Specialized implementations for specific type combinations
// - Custom trait definition for constraint reusability
// - Generic methods with their own type parameters
//
// Key Learning: Rust allows multiple generic parameters and specialized implementations that apply only when certain type conditions are met, enabling both flexible and precise type-level programming.

use std::cmp::Ordering;

fn main() {
    let r1 = Rectangle::new(5_i32, 6_i32);
    println!("Area of r1 {}", r1.area());

    let r2 = Rectangle::new(4.5, 9.0);
    println!("Area of r2 {}", r2.area());
    println!("Perimeter of r2 {}", r2.perimeter());
    println!("Is r2 square {}", r2.is_square());

    let r3 = Rectangle::new(5_u32, 100.0);
    println!("Area of r3 {}", r3.area());

    println!("can r2 hold inside r3 {}", r2.can_hold(&r3));
}

struct Rectangle<T, U> {
    width: T,
    height: U,
}

impl<T, U> Rectangle<T, U> {
    fn new(width: T, height: U) -> Self {
        Self { width, height }
    }
}

impl<T, U> Rectangle<T, U>
where
    T: Into<f64> + Clone,
    U: Into<f64> + Clone,
{
    fn area(&self) -> f64 {
        self.width.clone().into() * self.height.clone().into()
    }
}

impl Rectangle<f64, f64> {
    fn perimeter(&self) -> f64 {
        (self.width + self.height) * 2.0
    }

    fn is_square(&self) -> bool {
        if self.height.eq(&self.width) {
            return true;
        }
        false
    }
}

trait CanHoldTrait: PartialOrd + Clone + Into<f64> {}
impl<T: PartialOrd + Clone + Into<f64>> CanHoldTrait for T {}

impl<T, U> Rectangle<T, U>
where
    T: CanHoldTrait,
    U: CanHoldTrait,
{
    fn can_hold<T2: CanHoldTrait, U2: CanHoldTrait>(&self, other: &Rectangle<T2, U2>) -> bool {
        let width_cmp = self
            .width
            .clone()
            .into()
            .partial_cmp(&other.width.clone().into());

        let height_cmp = self
            .height
            .clone()
            .into()
            .partial_cmp(&other.height.clone().into());

        if let Some(Ordering::Less) = width_cmp {
            if let Some(Ordering::Less) = height_cmp {
                return true;
            }
        }
        false
    }
}
