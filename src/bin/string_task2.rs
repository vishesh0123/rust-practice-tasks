// Task: Unicode and UTF-8 String Analysis
//
// This task demonstrates:
// - Understanding the difference between characters and bytes in UTF-8 strings
// - Using chars() iterator to work with Unicode characters
// - Using bytes() iterator to access raw byte representation
// - Distinguishing character count (grapheme) from byte count for Unicode strings
// - Iterating over words in a string
// - Searching for characters within strings
// - Working with multi-language text (Latin, Cyrillic, Devanagari, Chinese)
//
// Key Learning: Rust strings are UTF-8 encoded, so character count and byte count differ for non-ASCII text; using chars() or bytes() iterators is essential for safe string manipulation across languages.

fn main() {
    let s1 = TextAnalyzer::new("Hello World".to_string());
    let s2 = TextAnalyzer::new("Здравствуйте".to_string());
    let s3 = TextAnalyzer::new("नमस्ते".to_string());
    let s4 = TextAnalyzer::new("你好".to_string());
    s1.print_info();
    s2.print_info();
    s3.print_info();
    s4.print_info();
}

#[derive(Debug)]
struct TextAnalyzer {
    text: String,
}
impl TextAnalyzer {
    fn new(text: String) -> Self {
        Self { text }
    }

    fn char_count(&self) -> usize {
        self.text.chars().count()
    }
    fn byte_count(&self) -> usize {
        self.text.len()
    }
    fn word_count(&self) -> usize {
        self.text.split(' ').count()
    }
    fn contains_char(&self, c: char) -> bool {
        for i in self.text.chars() {
            if i == c {
                return true;
            }
        }
        false
    }
    fn to_uppercase(&self) -> String {
        self.text.to_uppercase()
    }
    fn print_chars(&self) {
        for i in self.text.chars() {
            println!("{}", i);
        }
    }
    fn print_bytes(&self) {
        for i in self.text.bytes() {
            println!("{}", i);
        }
    }

    fn print_info(&self) {
        println!("Chars Repr");
        self.print_chars();
        println!("Bytes Repr");
        self.print_bytes();
        println!(
            "Text {}\nChar Count {}\nByte Count {}\nWord Count {}\n",
            self.text,
            self.char_count(),
            self.byte_count(),
            self.word_count()
        )
    }
}
