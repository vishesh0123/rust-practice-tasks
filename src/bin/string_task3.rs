// Task: Safe Unicode String Slicing and Iteration
//
// This task demonstrates:
// - The challenges of indexing strings at byte boundaries vs character boundaries
// - Safely extracting the first n characters from a string
// - Implementing safe substring extraction by character indices
// - Splitting strings at specific characters
// - Truncating strings to a maximum byte length while respecting character boundaries
// - Handling multi-byte UTF-8 characters (non-ASCII text like Cyrillic)
// - Why direct byte slicing with string indexing can panic on non-ASCII text
//
// Key Learning: String slicing by byte index is error-prone for Unicode; using character-based operations with proper boundary checking ensures safe manipulation of multi-byte UTF-8 strings.

fn main() {
    // let s = String::from("Здравствуйте");
    // let slice = &s[0..1];  // ❌ Panic: not on char boundary
    // let slice = &s[0];     // ❌ Error: can't index
    let slicer = StringSlicer::new("Здравствуйте".to_string());
    println!("first 5 char {}", slicer.get_first_n_chars(5));
    println!(
        "substring by char indices 0 to 2 {:?}",
        slicer.get_substring_safe(0, 2)
    );
    println!("split at char в {:?} ", slicer.split_at_char('в'));
    println!("truncate to max 11 bytes {}", slicer.truncate_to_bytes(11));
}

#[derive(Debug)]
struct StringSlicer {
    text: String,
}

impl StringSlicer {
    fn new(text: String) -> Self {
        Self { text }
    }
    fn get_first_n_chars(&self, n: usize) -> String {
        let each_char_bytes = self.text.bytes().len() / self.text.chars().count();
        (&self.text[0..(each_char_bytes * n)]).to_string()
    }

    fn get_substring_safe(&self, start: usize, end: usize) -> Option<String> {
        let each_char_bytes = self.text.bytes().len() / self.text.chars().count();
        let total_chars = self.text.chars().count();
        if start > end || end >= total_chars {
            return None;
        }
        Some((&self.text[(start * each_char_bytes)..((end + 1) * each_char_bytes)]).to_string())
    }

    fn split_at_char(&self, c: char) -> (String, String) {
        let each_char_bytes = self.text.bytes().len() / self.text.chars().count();
        let first = self.text.chars().position(|a| a == c);

        if first.is_none() {
            return (self.text.clone(), self.text.clone());
        }

        (
            (&self.text[0..(first.unwrap() * each_char_bytes)]).to_string(),
            (&self.text[(first.unwrap() * each_char_bytes)..]).to_string(),
        )
    }

    fn truncate_to_bytes(&self, max_bytes: usize) -> String {
        let each_char_bytes = self.text.bytes().len() / self.text.chars().count();
        let max_valid_bytes = max_bytes / each_char_bytes;
        (&self.text[0..max_valid_bytes + 1]).to_string()
    }
}
