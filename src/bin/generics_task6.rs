// Task: Advanced Generics with Trait Objects and Generic Functions
//
// This task demonstrates:
// - Generic struct for building queries (QueryBuilder<T>)
// - Trait objects (Box<dyn Fn>) for storing closures of different types
// - Generic lifetime parameters in methods ('a)
// - Generic free functions with trait bounds (find_max<T>)
// - Builder pattern combined with generics
// - Method chaining for fluent API design
// - Mixing trait objects with generic type parameters
//
// Key Learning: Trait objects enable storing different concrete implementations behind a common interface, and when combined with generics, they provide a powerful way to create flexible, extensible systems like query builders that work with any type.

use std::ops::Not;

fn main() {
    //Create a Vec<User> with at least 5 users
    let users = vec![
        User::new(1, "Alice", 30, true),
        User::new(2, "Bob", 25, false),
        User::new(3, "Charlie", 35, true),
        User::new(4, "David", 28, false),
        User::new(5, "Eve", 22, true),
    ];
    let qb = QueryBuilder::<User>::new("users")
        .filter(|user| user.age > 25)
        .filter(|user| user.active == true)
        .limit(2)
        .execute(&users);
    println!("result : {:#?}", qb);
    println!("Oldest user by age {:?}", find_max(&users));
}

#[derive(Debug, PartialEq, Clone)]
struct User {
    id: u32,
    name: String,
    age: u32,
    active: bool,
}

impl PartialOrd for User {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.age.partial_cmp(&other.age)
    }
}

impl User {
    fn new(id: u32, name: &str, age: u32, active: bool) -> Self {
        Self {
            id,
            name: name.to_string(),
            age,
            active,
        }
    }
}

struct QueryBuilder<T> {
    table: String,
    filters: Vec<Box<dyn Fn(&T) -> bool>>,
    limit: Option<usize>,
}

impl<T> QueryBuilder<T> {
    fn new(table: &str) -> Self {
        Self {
            table: table.to_string(),
            filters: Vec::new(),
            limit: None,
        }
    }

    fn filter<F>(mut self, predicate: F) -> Self
    where
        F: Fn(&T) -> bool + 'static,
    {
        self.filters.push(Box::new(predicate));
        self
    }

    fn limit(mut self, n: usize) -> Self {
        self.limit = Some(n);
        self
    }
    fn execute<'a>(&self, data: &'a [T]) -> Vec<&'a T> {
        let mut vec = Vec::<&T>::new();
        let mut limit = 0;
        if self.limit.is_some() {
            limit = self.limit.unwrap();
        }
        for i in data {
            let mut failed = false;
            for f in &self.filters {
                if f(i).not() {
                    failed = true;
                }
            }
            if failed.not() {
                vec.push(i);
                if vec.len() == limit {
                    break;
                }
            }
        }
        vec
    }
}

fn find_max<T: PartialOrd + Clone>(items: &[T]) -> Option<T> {
    if items.is_empty() {
        return None;
    }
    let mut max = items.first().unwrap();
    for i in items {
        if i > max {
            max = i;
        }
    }
    Some(max.clone())
}
