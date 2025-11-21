// Task: Tuple Structs and Mathematical Operations
//
// This task demonstrates:
// - Defining and using tuple structs (struct with unnamed fields)
// - Implementing multiple independent structs with their own impl blocks
// - Associated functions for creating instances (constructors and factory methods)
// - Methods that operate on struct data (magnitude, dot product, color mixing)
// - Accessing tuple struct fields by index within methods
//
// Key Learning: Tuple structs are a lightweight way to group data when field names aren't necessary. Each struct can have its own impl block with methods that encapsulate behavior specific to that data type.

use num_traits::Pow;

fn main() {
    let v1 = Vector3D::unit_x();
    let v2 = Vector3D::zero();
    let v3 = Vector3D::new(1.0, 8.2, 9.0);
    v1.print_vector();
    v2.print_vector();
    v3.print_vector();
    println!("Magnitude of v3 {}", v3.magnitude());
    println!("Dot Product of v1 and v3 {}", v1.dot(&v3));
    println!("Addition of v2 and v3 {:?}", v2.add(&v3));
    println!("Scale v1 by factor 5 {:?}", v1.scale(5.0));

    let c1 = Color::blue();
    let c2 = Color::red();
    c1.print_color();
    c2.print_color();
    println!("Mixing blue and red {:?}", c1.mix(&c2));
}

#[derive(Debug)]
struct Vector3D(f64, f64, f64);

impl Vector3D {
    fn new(x: f64, y: f64, z: f64) -> Self {
        Self(x, y, z)
    }

    fn zero() -> Self {
        Self(0.0, 0.0, 0.0)
    }

    fn unit_x() -> Self {
        Self(1.0, 0.0, 0.0)
    }
    fn unit_y() -> Self {
        Self(0.0, 1.0, 0.0)
    }
    fn unit_z() -> Self {
        Self(0.0, 0.0, 1.0)
    }

    fn magnitude(&self) -> f64 {
        (self.0.pow(2_f64) + self.1.pow(2_f64) + self.2.pow(2_f64)).sqrt()
    }
    fn dot(&self, other: &Self) -> f64 {
        (self.0 * other.0) + (self.1 * other.1) + (self.2 * other.2)
    }
    fn add(&self, other: &Self) -> Self {
        Self(self.0 + other.0, self.1 + other.1, self.2 + other.2)
    }
    fn scale(&self, factor: f64) -> Self {
        Self(self.0 * factor, self.1 * factor, self.2 * factor)
    }

    fn print_vector(&self) {
        println!("{:?}", self);
    }
}

#[derive(Debug)]
struct Color(u8, u8, u8);

impl Color {
    fn new(r: u8, g: u8, b: u8) -> Self {
        Self(r, g, b)
    }
    fn red() -> Self {
        Self(255, 0, 0)
    }
    fn green() -> Self {
        Self(0, 255, 0)
    }
    fn blue() -> Self {
        Self(0, 0, 255)
    }

    fn mix(&self, other: &Self) -> Self {
        Self(
            (self.0 + other.0) / 2,
            (self.1 + other.1) / 2,
            (self.2 + other.2) / 2,
        )
    }

    fn print_color(&self) {
        println!("{:?}", self);
    }
}
