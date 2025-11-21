fn main() {
    let mut buff = TextBuffer::new();
    buff.append_char('a');
    buff.append_text("hello");
    buff.append_text("John");
    buff.print_buffer();

    buff.replace_text("hello", "hellooooooooooo");
    buff.print_buffer();
    let s1 = String::from("Hi");
    let s2 = String::from("John");
    let s3 = s1 + &s2;
    // println!("s1 {:?}", s1); will fail as s1 is moved
    println!("s3 {}", s3);

    let s1 = String::from("Hello");
    let s2 = String::from("world");
    let s3 = format!("{}, {}!", s1, s2);
    println!("{}", s1); // ✅ Still works!
}

#[derive(Debug)]
struct TextBuffer {
    content: String,
}

impl TextBuffer {
    fn new() -> Self {
        Self {
            content: String::new(),
        }
    }

    fn append_text(&mut self, text: &str) {
        self.content.push_str(text);
    }
    fn append_char(&mut self, char: char) {
        self.content.push(char);
    }
    fn replace_text(&mut self, old: &str, new: &str) {
        let updated = self.content.replace(old, new);
        self.content = updated;
    }
    fn get_content(&self) -> &str {
        &self.content
    }
    fn clear(&mut self) {
        self.content.clear();
    }

    fn print_buffer(&self) {
        println!("{:?}", self);
    }
}
