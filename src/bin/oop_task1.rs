// Task: Trait Objects and Polymorphism
//
// This task demonstrates:
// - Trait objects using `Box<dyn Trait>` for dynamic polymorphism
// - Heterogeneous collections storing different types implementing the same trait
// - Runtime polymorphism allowing different types to have different implementations
// - Type safety enforcement at compile time (only types implementing Draw can be added)
//
// Key Learning: Trait objects enable storing different concrete types in the same collection
// by treating them through their common trait interface, providing runtime polymorphism while
// maintaining type safety.

fn main() {
    let s = Screen {
        components: vec![
            Box::new(Button {
                width: 1,
                height: 5,
                label: "button1".to_string(),
            }),
            Box::new(Button {
                width: 10,
                height: 50,
                label: "button2".to_string(),
            }),
            Box::new(TextField {
                width: 10,
                height: 8,
                placeholder: "textfield1".to_string(),
            }),
            Box::new(Image {
                width: 5,
                height: 9,
                path: "/image1.jpg".to_string(),
            }),
        ],
    };
    s.run();

    // Try to add a String to the components vec and observe the compiler error
    // this will result in compiler error string doesnt implement draw trait
}

trait Draw {
    fn draw(&self);
}

struct Button {
    width: u32,
    height: u32,
    label: String,
}

struct TextField {
    width: u32,
    height: u32,
    placeholder: String,
}

struct Image {
    width: u32,
    height: u32,
    path: String,
}

impl Draw for Button {
    fn draw(&self) {
        println!(
            "Drawing Button: {} ({}x{})",
            self.label, self.width, self.height
        );
    }
}

impl Draw for TextField {
    fn draw(&self) {
        println!(
            "Drawing TextField: {} ({}x{})",
            self.placeholder, self.width, self.height
        );
    }
}

impl Draw for Image {
    fn draw(&self) {
        println!(
            "Drawing Image: {} ({}x{})",
            self.path, self.width, self.height
        );
    }
}

struct Screen {
    components: Vec<Box<dyn Draw>>,
}

impl Screen {
    fn run(&self) {
        for i in self.components.iter() {
            i.draw();
        }
    }
}
