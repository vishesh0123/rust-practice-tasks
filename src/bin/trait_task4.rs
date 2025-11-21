// Task: Dynamic Dispatch and Trait Objects with Box<dyn Trait>
//
// This task demonstrates:
// - Differences between static dispatch (impl Trait) and dynamic dispatch (dyn Trait)
// - Why impl Trait cannot return different types in if/else branches (compiler needs compile-time size knowledge)
// - Using Box<dyn Trait> for runtime polymorphism (dynamic dispatch)
// - Storing different types that implement the same trait in a single collection
// - The trade-off between static dispatch (zero-cost, monomorphization) and dynamic dispatch (runtime overhead, flexibility)
//
// Key Learning: Trait objects (Box<dyn Trait>) enable storing different types that share a trait in the same container at runtime, but sacrifice compile-time type information. Static dispatch (impl Trait) is more efficient when return types are known at compile time.

fn main() {
    let button = create_button("hello");
    let textbox = create_textbox("this is textbox");
    let default_w = create_default_widget();
    let w1_dyn = create_widget_dynamic("button");
    let w2_dyn = create_widget_dynamic("d");

    println!("{}", button.render());
    println!("{}", textbox.render());
    println!("{}", default_w.render());

    let mix_widgets = vec![w1_dyn, w2_dyn];
    render_all(mix_widgets);
}

trait Renderable {
    fn render(&self) -> String;
}

struct Button {
    label: String,
}

struct TextBox {
    content: String,
}

struct Image {
    url: String,
}

impl Renderable for Button {
    fn render(&self) -> String {
        format!("Rendered a Button with label {}", self.label)
    }
}
impl Renderable for TextBox {
    fn render(&self) -> String {
        format!("Rendered a TextBox with content {}", self.content)
    }
}
impl Renderable for Image {
    fn render(&self) -> String {
        format!("Rendered an Image with url {}", self.url)
    }
}

fn create_button(label: &str) -> impl Renderable {
    Button {
        label: label.to_string(),
    }
}

fn create_textbox(content: &str) -> impl Renderable {
    TextBox {
        content: content.to_string(),
    }
}

fn create_default_widget() -> impl Renderable {
    Button {
        label: "Default".to_string(),
    }
}

// this will not compile
// In short we can say that here if and else return different type thats why its not compiling
// but because we want to return anything here that implements renderable trait , it should work?
// its not working because ,compiler must know at compile time whats the size/type of data that we are returning
// so that it allocates that space on stack , this checking is done on compile time not runtime
// fn create_widget(widget_type: &str) -> impl Renderable {
//     if widget_type == "button" {
//         Button {
//             label: "Click me".to_string(),
//         }
//     } else {
//         TextBox {
//             content: "Enter text".to_string(),
//         }
//     }
// }

fn create_widget_dynamic(widget_type: &str) -> Box<dyn Renderable> {
    if widget_type == "button" {
        Box::new(Button {
            label: "Click me".to_string(),
        })
    } else if widget_type == "textbox" {
        Box::new(TextBox {
            content: "Enter text".to_string(),
        })
    } else {
        Box::new(Image {
            url: "".to_string(),
        })
    }
}

fn render_all(widgets: Vec<Box<dyn Renderable>>) {
    for i in widgets {
        println!("{}", i.render());
    }
}
