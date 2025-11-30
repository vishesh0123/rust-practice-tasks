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
