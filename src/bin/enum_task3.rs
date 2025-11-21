// Task: Enum Variants with Named and Tuple Fields
//
// This task demonstrates:
// - Unit variants (variants with no data)
// - Tuple variants (variants with unnamed fields)
// - Struct variants (variants with named fields)
// - Deriving Debug trait for enum values
// - Pattern matching with named fields in match expressions
// - Filtering and counting specific enum variants
// - Underscore patterns to ignore unwanted values
//
// Key Learning: Enums can have variants with different structures (unit, tuple, or struct-like), allowing you to store different types and amounts of data while maintaining type safety and exhaustive pattern matching.

fn main() {
    let mut logger = Logger::new();
    logger.log(Event::Quit);
    logger.log(Event::KeyPress('"'));
    logger.log(Event::MouseClick { x: 10, y: 20 });
    logger.log(Event::MouseMove { x: 15, y: 25 });
    logger.log(Event::Resize(800, 600));
    logger.print_all();
    let mouse_event_count = logger.count_mouse_events();
    println!("Number of mouse events: {}", mouse_event_count);
}

#[derive(Debug)]
enum Event {
    KeyPress(char),
    MouseClick { x: i32, y: i32 },
    MouseMove { x: i32, y: i32 },
    Resize(u32, u32),
    Quit,
}

impl Event {
    fn describe(&self) -> String {
        match self {
            Self::KeyPress(c) => format!("KeyPress: {}", c),
            Self::MouseClick { x, y } => format!("MouseClick: ({}, {})", x, y),
            Self::MouseMove { x, y } => format!("MouseMove: ({}, {})", x, y),
            Self::Resize(width, height) => format!("Resize: ({} x {})", width, height),
            Self::Quit => "Quit".into(),
        }
    }
    fn is_mouse_event(&self) -> bool {
        match self {
            Self::MouseClick { x: _, y: _ } => true,
            Self::MouseMove { x: _, y: _ } => true,
            _ => false,
        }
    }
}

#[derive(Debug)]
struct Logger {
    events: Vec<Event>,
}

impl Logger {
    fn new() -> Self {
        Logger { events: Vec::new() }
    }

    fn log(&mut self, event: Event) {
        self.events.push(event);
    }
    fn print_all(&self) {
        println!("log events: {:?}", self.events);
    }
    fn count_mouse_events(&self) -> usize {
        let mut count = 0;
        for i in self.events.iter() {
            match i {
                Event::MouseClick { x: _, y: _ } => {
                    count += 1;
                }
                Event::MouseMove { x: _, y: _ } => {
                    count += 1;
                }
                _ => {}
            }
        }
        count
    }
}
