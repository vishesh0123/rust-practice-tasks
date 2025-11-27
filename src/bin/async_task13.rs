use std::{
    pin::{Pin, pin},
    ptr::null,
};

fn main() {
    let data = pin!(SelfRerential::new("self".to_string()));
    let data = data.init();
    println!("data : {}", data.get_data());
    println!("pointer value: {}", data.get_pointer_value());
}

struct SelfRerential {
    data: String,
    pointer: *const String,
}

impl SelfRerential {
    fn new(text: String) -> Self {
        Self {
            data: text,
            pointer: null(),
        }
    }

    fn init(mut self: Pin<&mut Self>) -> Pin<&mut Self> {
        self.as_mut().pointer = &self.data as *const String;
        self
    }

    fn get_data(&self) -> &str {
        &self.data
    }

    fn get_pointer_value(self: Pin<&mut Self>) -> &str {
        unsafe { &*self.pointer }
    }
}
