// Task: Advanced Lifetimes - Bounds, Static Lifetimes, and Trait Lifetimes
//
// This task demonstrates:
// - Lifetime elision for single input and output references
// - Lifetime bounds (outlives constraints) using 'b: 'a syntax
// - Static lifetimes ('static) for string literals and constants
// - Lifetimes in trait objects and generic constraints
// - Complex lifetime relationships in nested structures and methods
//
// Key Learning: Lifetime bounds enforce that one lifetime must outlive another, preventing unsafe situations where returning a reference would outlive the borrowed data. Static lifetimes represent data that lives for the entire program duration.

fn main() {
    let s1 = "hello";
    let s2 = "visheh!!";

    println!("{}", first_word(s1));
    println!("{}", get_default(s1, "default"));
    println!("{}", concatenate(s1, s2));

    let data = String::from("some data");
    let ctx = Context { data: &data };
    let parser = Parser::new(&ctx);
    let result = parser.parse();
    println!("Parsed: {}", result);

    let long_lived = String::from("long");
    let result;
    {
        let short_lived = String::from("short");
        result = choose_str(&long_lived, &short_lived, false);
        println!("Inside: {}", result);
    } // here short lived dropped. to use result after this there must be short_lived valid
    // What happens if you use result here -compiler errror

    println!("{}", get_static_str());
    println!("{}", append_static("hello"));
}

// No explicit lifetime annotations needed here as there is exactly one input and it assigns lifetime of that
// input to all outputs
fn first_word(s: &str) -> &str {
    s.split(' ').collect::<Vec<&str>>().first().unwrap()
}

// In this compiler unable to infer lifetimes as it doesn't know if output will be input or default
// so we need to ensure compiler that return ref will live min(input and default).
// return ref can not be used when either of default or input will be dropped.
fn get_default<'a>(input: &'a str, default: &'a str) -> &'a str {
    if input.is_empty() { default } else { input }
}

fn concatenate(s1: &str, s2: &str) -> String {
    s1.to_string() + s2
}

struct Context<'a> {
    data: &'a str,
}

struct Parser<'c, 'a> {
    context: &'c Context<'a>,
}

impl<'c, 'a> Parser<'c, 'a> {
    fn new(context: &'c Context<'a>) -> Self {
        Self { context }
    }

    fn parse(&self) -> &'a str {
        self.context.data
    }
}

fn choose_str<'a, 'b>(s1: &'a str, s2: &'b str, use_first: bool) -> &'a str
where
    'b: 'a, // Lifetime bound: 'b must outlive 'a
{
    if use_first { s1 } else { s2 }
}

fn get_static_str() -> &'static str {
    "This lives forever!"
}

fn append_static(s: &str) -> String {
    let static_part: &'static str = " - with static suffix";
    format!("{}{}", s, static_part)
}
