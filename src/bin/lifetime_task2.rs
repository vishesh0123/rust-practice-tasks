// Task: Lifetimes in Structs and Methods
//
// This task demonstrates:
// - Declaring lifetime parameters in struct definitions
// - Multiple struct fields with the same lifetime
// - Lifetime constraints in method implementations
// - Methods that return types with lifetime parameters
// - Using different lifetimes for different struct fields
//
// Key Learning: Structs that contain references must declare lifetime parameters to specify how long the borrowed data must remain valid. When a struct borrows data, that data must outlive any instance of the struct that holds references to it.

fn main() {
    let book1 = Book::new("Healthy habits", "Vishesh", 500);
    println!("Info: {}", book1.get_info());

    let book;
    {
        let title = String::from("Rust Book");
        let author = String::from("Steve Klabnik");
        book = Book::new(&title, &author, 500); // by def. title and author should live as long as book lives
        println!("Inside: {}", book.get_info());
    } // title and author dropped here and now we cant use book furthur as it contains invalid data and compiler 
    // will enforce this
    // println!("Outside: {}", book.get_info()); // not compile

    let first = "firststring";
    {
        let second = "secondstr";
        let cmp = Comparison { first, second };
    }

    let excerpt = book1.create_excerpt("excerpt", 1);
    println!("{:?}", excerpt);
}

struct Book<'a> {
    title: &'a str,
    author: &'a str,
    page_count: u32,
}

#[derive(Debug)]
struct Excerpt<'a> {
    text: &'a str,
    page: u32,
}

impl<'a> Book<'a> {
    fn new(title: &'a str, author: &'a str, page_count: u32) -> Self {
        Self {
            title,
            author,
            page_count,
        }
    }

    fn get_info(&self) -> String {
        format!(
            "Title {},Author {}, Page Count {}",
            self.title, self.author, self.page_count
        )
    }

    fn create_excerpt(&self, text: &'a str, page: u32) -> Excerpt<'a> {
        Excerpt { text, page }
    }
}
struct Comparison<'a, 'b> {
    first: &'a str,
    second: &'b str,
}

fn create_book_and_excerpt<'a>(title: &'a str, author: &'a str) -> (Book<'a>, Excerpt<'a>) {
    let book = Book::new(title, author, 1);
    let excerpt = book.create_excerpt("excerpt", 1);
    (book, excerpt)
}
