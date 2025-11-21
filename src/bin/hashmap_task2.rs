use std::collections::HashMap;

fn main() {
    let mut counter = WordCounter::new();
    counter.add_text("hello world wonderful world hello hello");
    counter.print_all();
    println!("Most common word: {:?}", counter.most_common())
}

struct WordCounter {
    counts: HashMap<String, usize>,
}

impl WordCounter {
    fn new() -> Self {
        Self {
            counts: HashMap::new(),
        }
    }

    fn add_word(&mut self, word: String) {
        *self.counts.entry(word).or_insert(0) += 1;
    }

    fn add_text(&mut self, text: &str) {
        for i in text.split(' ') {
            self.add_word(i.to_string());
        }
    }
    fn get_count(&self, word: &str) -> usize {
        self.counts.get(word).copied().unwrap_or_default()
    }
    fn most_common(&self) -> Option<(String, usize)> {
        let mut most_frequent = (&String::new(), 0_usize);
        for (k, v) in &self.counts {
            if *v > most_frequent.1 {
                most_frequent = (k, *v)
            }
        }
        if most_frequent.1 == 0 {
            return None;
        }
        Some((most_frequent.0.clone(), most_frequent.1))
    }
    fn words_with_count(&self, n: usize) -> Vec<String> {
        let mut new: Vec<String> = Vec::new();
        for (k, v) in &self.counts {
            if *v == n {
                new.push(k.clone());
            }
        }
        new
    }
    fn print_all(&self) {
        println!("{:?}", self.counts);
    }
}
