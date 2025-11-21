// Task: Generic Trait Bounds and Polymorphic Functions
//
// This task demonstrates:
// - Using trait bounds with generic type parameters (T: Summarizable)
// - Alternative syntax using impl Trait for function parameters
// - Defining functions that work with any type implementing a trait
// - Working with slices of generic types that implement a trait
// - Trait methods that use other trait methods (full_summary calls author and summarize)
//
// Key Learning: Generic trait bounds allow you to write flexible, reusable functions that work with any type implementing a specific trait, enabling polymorphism through compile-time monomorphization. Both <T: Trait> and impl Trait syntax are powerful for abstracting over concrete types.

use std::cmp::Ordering;

fn main() {
    let blog = BlogPost {
        title: "health".to_string(),
        author: "viss".to_string(),
        content: "Health is wealth!!!!".to_string(),
    };
    let blog1 = BlogPost {
        title: "tech".to_string(),
        author: "viss".to_string(),
        content: "Tech is the future!!!!".to_string(),
    };
    let blog2 = BlogPost {
        title: "science".to_string(),
        author: "viss".to_string(),
        content: "Science is the key to the future!!!!".to_string(),
    };
    let tweet = Tweet {
        username: "viss".to_string(),
        content: "Rust is awesome!!!".to_string(),
        likes: 100,
    };
    print_summary(&blog);
    print_summary_alt(&blog);
    print_summary(&tweet);
    print_summary_alt(&tweet);
    println!(
        "Longest summary blog and blog 1 {}",
        longest_summary(&blog, &blog1)
    );
    let blog_posts = vec![blog, blog1, blog2];
    notify_multiple(&blog_posts);
}

struct BlogPost {
    title: String,
    author: String,
    content: String,
}

struct Tweet {
    username: String,
    content: String,
    likes: u32,
}

trait Summarizable {
    fn summarize(&self) -> String;
    fn author(&self) -> String;
    fn full_summary(&self) -> String {
        format!("Summary by {}: {}", self.author(), self.summarize())
    }
}

impl Summarizable for BlogPost {
    fn summarize(&self) -> String {
        let vec_of_chars = self.content.chars().collect::<Vec<char>>();
        let len = if vec_of_chars.len() > 50 {
            50
        } else {
            vec_of_chars.len()
        };
        vec_of_chars[0..len].iter().collect::<String>()
    }
    fn author(&self) -> String {
        self.author.clone()
    }
}
impl Summarizable for Tweet {
    fn summarize(&self) -> String {
        self.content.clone()
    }
    fn author(&self) -> String {
        format!("@{}", self.username)
    }
}

fn print_summary<T: Summarizable>(item: &T) {
    println!("{}", item.full_summary());
}

fn print_summary_alt(item: &impl Summarizable) {
    println!("{}", item.full_summary());
}

fn longest_summary<T: Summarizable>(item1: &T, item2: &T) -> String {
    let item1_summary = item1.full_summary();
    let item2_summary = item2.full_summary();
    match item1_summary.len().cmp(&item2_summary.len()) {
        Ordering::Equal => item1_summary,
        Ordering::Greater => item1_summary,
        Ordering::Less => item2_summary,
    }
}

fn notify_multiple<T: Summarizable>(items: &[T]) {
    println!("You have {} Items", items.len());
    items
        .iter()
        .for_each(|item| println!("{}", item.full_summary()));
}
