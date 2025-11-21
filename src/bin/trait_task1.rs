fn main() {
    let circle = Circle { radius: 5.0 };
    let rectangle = Rectangle {
        width: 5.0,
        height: 6.9,
    };
    let traingle = Triangle {
        base: 5.0,
        height: 9.3,
    };
    circle.draw();
    traingle.draw();
    rectangle.draw();

    println!("circle desc {}", circle.description());
    println!("traingle desc {}", traingle.description());
    println!("rectangle desc {}", rectangle.description());
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

struct Triangle {
    base: f64,
    height: f64,
}

trait Drawable {
    fn draw(&self);
    fn description(&self) -> String {
        String::from("A drawable object")
    }
}

impl Drawable for Circle {
    fn description(&self) -> String {
        String::from("A Circular Shape")
    }
    fn draw(&self) {
        println!("Drawing a circle with radius {}", self.radius);
    }
}
impl Drawable for Rectangle {
    fn draw(&self) {
        println!(
            "Drawing a Rectangle with width {} and height {}",
            self.width, self.height
        );
    }
}

impl Drawable for Triangle {
    fn draw(&self) {
        println!(
            "Drawing a traingle with base {} and height {}",
            self.base, self.height
        )
    }
}
