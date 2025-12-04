// Task: State Pattern with Runtime Polymorphism
//
// This task demonstrates:
// - The State design pattern using trait objects for dynamic behavior dispatch
// - Encapsulating state-specific behavior within different state implementations
// - State transitions managed through trait methods returning new boxed states
// - Restricting valid operations at runtime based on the current state
// - Using `Option<Box<dyn State>>` to manage state ownership and transitions
//
// Key Learning: The State pattern with trait objects allows behavior to change based on the
// current state at runtime, with invalid transitions caught through method signatures rather
// than compile-time types.

fn main() {
    let mut post = Post::new();
    post.add_text("I ate a salad for lunch today");
    assert_eq!("", post.content()); // Draft - no content

    post.request_review();
    assert_eq!("", post.content()); // Pending - still no content

    post.approve();
    assert_eq!("I ate a salad for lunch today", post.content()); // Published!
}

struct Post {
    state: Option<Box<dyn State>>,
    content: String,
}

impl Post {
    fn new() -> Self {
        Self {
            state: Some(Box::new(Draft {})),
            content: "".to_string(),
        }
    }

    fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }

    fn content(&self) -> &str {
        self.state.as_ref().unwrap().content(self)
    }

    fn request_review(&mut self) {
        if let Some(state) = self.state.take() {
            self.state = Some(state.request_review());
        }
    }

    fn approve(&mut self) {
        if let Some(state) = self.state.take() {
            self.state = Some(state.approve());
        }
    }
}

trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
    fn approve(self: Box<Self>) -> Box<dyn State>;
    fn content<'a>(&self, post: &'a Post) -> &'a str {
        ""
    }
}
struct Draft {}

impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        Box::new(PendingReview {})
    }

    fn approve(self: Box<Self>) -> Box<dyn State> {
        self
    }
}
struct PendingReview {}

impl State for PendingReview {
    fn approve(self: Box<Self>) -> Box<dyn State> {
        Box::new(Published {})
    }

    fn request_review(self: Box<Self>) -> Box<dyn State> {
        self
    }
}

struct Published {}

impl State for Published {
    fn approve(self: Box<Self>) -> Box<dyn State> {
        self
    }

    fn request_review(self: Box<Self>) -> Box<dyn State> {
        self
    }

    fn content<'a>(&self, post: &'a Post) -> &'a str {
        &post.content
    }
}
