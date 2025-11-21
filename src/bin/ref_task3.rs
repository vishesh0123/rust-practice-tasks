// Task: Multiple Immutable References and Shared Borrowing
//
// This task demonstrates:
// - Creating multiple immutable references to the same data
// - How immutable borrowing allows concurrent read access
// - The difference between mutable and immutable references
// - Scope-based reference lifetime management
// - When mutable operations can occur after immutable references are no longer used
//
// Key Learning: Multiple immutable references can exist simultaneously, allowing safe concurrent reads; mutable operations are only allowed when no immutable references are in scope.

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
