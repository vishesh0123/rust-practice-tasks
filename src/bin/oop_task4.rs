// Task: State Pattern with Type-Level Encoding
//
// This task demonstrates:
// - The State pattern using distinct types instead of trait objects
// - Compile-time enforcement of valid state transitions through different types
// - Type state pattern where each state is a separate struct with only valid methods
// - Preventing invalid operations at compile time (no runtime checks needed)
// - Ownership-based state transitions using consuming methods
//
// Key Learning: Type-level state encoding provides compile-time safety by using the type
// system to enforce valid state transitions, making invalid states unrepresentable in code
// and eliminating runtime assertion checks.

fn main() {
    let mut draft = Post::new(); // Type: DraftPost
    draft.add_text("I ate a salad for lunch today");
    // draft.content(); // ❌ Compile error! DraftPost has no content()

    let pending = draft.request_review(); // Type: PendingReviewPost
    // pending.content(); // ❌ Compile error! PendingReviewPost has no content()

    let post = pending.approve(); // Type: Post
    assert_eq!("I ate a salad for lunch today", post.content()); // ✅ Works!
}

struct DraftPost {
    content: String,
}

impl DraftPost {
    fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }

    fn request_review(self) -> PendingReviewPost {
        PendingReviewPost {
            content: self.content,
        }
    }
}

struct PendingReviewPost {
    content: String,
}

impl PendingReviewPost {
    fn approve(self) -> Post {
        Post {
            content: self.content,
        }
    }
}

struct Post {
    content: String,
}

impl Post {
    fn new() -> DraftPost {
        DraftPost {
            content: "".to_string(),
        }
    }

    fn content(&self) -> &str {
        &self.content
    }
}
