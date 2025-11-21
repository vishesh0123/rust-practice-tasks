#[derive(Debug)]
struct Document {
    content: String,
}
impl Document {
    fn read(&self) -> &str {
        &self.content
    }
    fn word_count(&self) -> usize {
        self.content.len()
    }
    fn append(&mut self, text: &str) {
        self.content.push_str(text);
    }
    fn clear(&mut self) {
        self.content = String::new();
    }
}
fn main() {
    let mut doc = Document {
        content: String::from("init"),
    };
    let reader1 = doc.read(); // 1st immutable ref to content of doc
    let reader2 = doc.read(); // 2nd immutable ref to content of doc
    println!("reader 1 {}", reader1);
    println!("reader 2 {}", reader2);
    doc.append("Hi"); // we can append here considering reader1,2 is not used after this
    println!("doc {:?}", doc);
    doc.clear();
}
