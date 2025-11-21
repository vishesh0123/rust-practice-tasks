// Task: Multiple Lifetime Parameters and Lifetime Elision
//
// This task demonstrates:
// - Basic lifetime annotations with multiple parameters
// - When lifetimes must be explicitly declared
// - Lifetime elision rules (when compiler can infer lifetimes automatically)
// - The difference between independent lifetimes and shared lifetimes
// - How the compiler prevents dangling references
//
// Key Learning: When a function returns a reference, the compiler must know which input parameter the output borrows from. If multiple inputs could be borrowed, you must explicitly annotate lifetimes to specify the relationship, allowing the compiler to enforce that the return value remains valid.

use std::cmp::Ordering;

fn main() {
    let a = "hello";
    let b = "vishesh!!";
    println!("{}", first_or_second(a, b, true));
    println!("{}", first_or_second(a, b, false));
    println!("{}", always_first(a, b));
    println!("{}", longer_string(a, b));

    let string1 = "long string".to_string();
    let result;
    {
        let string2 = "short".to_string();
        result = longer_string(&string1, &string2); // here result is ref of s1
        println!("Inside Scope {}", result);
    }
    // println!("Ou of the scope {}", result); this will not compile
    // by the defination of longer string function we have implemented
    // both &string1 and &string2 should live at least untill result is last used/ or untill result lives
    // but here &string2 doesnt lives as long as result and its dropped earlier and at compile time
    // compiler detects that. On high level it might seem ok. code that in result there is ref of string1 and
    // string1 is lives as long as result but compiler doesnt know if result will hold ref of string1 or string2.
    // by lifetimes mentioned in function defination it forces compiler to check both ref of string1 and string2 that
    // both ref are valid as long as result is valid/last used
}

fn first_or_second<'a>(first: &'a str, second: &'a str, choose_first: bool) -> &'a str {
    if choose_first { first } else { second }
}

fn always_first<'a, 'b>(first: &'a str, second: &'b str) -> &'a str {
    first
}

fn longer_string<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    match s1.len().cmp(&s2.len()) {
        Ordering::Equal => s1,
        Ordering::Greater => s1,
        Ordering::Less => s2,
    }
}

// this doesnt compile because s is immidiately dropped at the end of function call and ref will be pointing to invalid
// data , to prevent dangling pointer it doesnt compile
// fn return_local<'a>() -> &'a str {
//     let s = String::from("hello");
//     s.as_str()
// }
