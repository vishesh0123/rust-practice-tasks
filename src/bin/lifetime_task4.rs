// Task: Lifetimes with Traits, Generics, and PhantomData
//
// This task demonstrates:
// - Lifetime parameters in trait definitions and implementations
// - Generic types with multiple lifetime parameters
// - Using PhantomData to properly manage unused lifetime parameters
// - Complex trait bounds with lifetimes in generic functions
// - Combining lifetimes with associated types in trait implementations
// - Lifetimes with closures and higher-order functions
//
// Key Learning: When working with traits and generics, lifetime parameters must be carefully declared and propagated through the entire type hierarchy. PhantomData helps the compiler track lifetimes that aren't directly used in field types but are semantically important to the struct's contract.

use std::{collections::HashMap, marker::PhantomData};

fn main() {
    // a. Create some long-lived string data
    let long_lived_data1 = String::from("This is some long-lived data 1.");
    let long_lived_data2 = String::from("This is some long-lived data 2.");

    // b. Create a StringCache and insert some entries
    let mut cache = StringCache {
        data: HashMap::new(),
    };
    cache.insert("data1".into(), &long_lived_data1);
    cache.insert("data2".into(), &long_lived_data2);

    //  Create a CachedProcessor and use the process method with a closure

    let mut cached_processor = CachedProcessor::new(&mut cache);
    let result = cached_processor.process("data1".into(), || "Computed data for data1");
    println!("Processed result: {}", result);

    // d. Use process_with_context with your cache
    let context = "Default context data";
    let keys = vec!["data1".into(), "data2".into(), "data3".into()];
    let transformed = process_with_context(&mut cache, &keys, context, |key, data| {
        format!("Key: {}, Data: {}", key, data)
    });
    for line in transformed {
        println!("{}", line);
    }

    let s1 = String::from("hello");
    {
        let s2 = String::from("world!");
        let result = longest_or_default(&s1, &s2, "default");
        println!("{}", result);
    }

    let data1 = String::from("data1");
    let data2 = String::from("data2");

    let mut cache = StringCache {
        data: HashMap::new(),
    };
    {
        cache.insert("key1".to_string(), &data1);
        // data1 must outlive the cache!
    }
    println!("{:?}", cache.get(&"key1".to_string()));
}

trait Cache<'a> {
    type Key;
    type Value;

    fn get(&self, key: &Self::Key) -> Option<&Self::Value>;
    fn insert(&mut self, key: Self::Key, value: Self::Value);
}

struct StringCache<'a> {
    data: HashMap<String, &'a str>,
}

impl<'a> Cache<'a> for StringCache<'a> {
    type Key = String;
    type Value = &'a str;

    fn get(&self, key: &Self::Key) -> Option<&Self::Value> {
        let a = self.data.get(key);
        a
    }
    fn insert(&mut self, key: Self::Key, value: Self::Value) {
        self.data.insert(key, value);
    }
}

struct CachedProcessor<'a, 'b, T>
where
    T: Cache<'a>,
{
    cache: &'b mut T,
    _phantom: std::marker::PhantomData<&'a ()>,
}

impl<'a, 'b, T> CachedProcessor<'a, 'b, T>
where
    T: Cache<'a, Key = String, Value = &'a str>,
{
    fn new(cache: &'b mut T) -> Self {
        Self {
            cache,
            _phantom: PhantomData::default(),
        }
    }

    fn process(&mut self, key: String, compute: impl FnOnce() -> &'a str) -> &'a str {
        if let Some(cd) = self.cache.get(&key) {
            return *cd;
        }

        let res = compute();
        self.cache.insert(key, res);

        res
    }
}

fn process_with_context<'a, 'b, T, F>(
    cache: &'b mut T,
    keys: &[String],
    context: &'a str,
    transform: F,
) -> Vec<String>
where
    T: Cache<'a, Key = String, Value = &'a str>,
    F: Fn(&str, &'a str) -> String,
{
    let mut res = Vec::<String>::new();
    for i in keys {
        let data = cache.get(i).unwrap_or(&context);
        res.push(transform(i, data));
    }
    res
}

fn longest_or_default<'a, 'b>(s1: &'a str, s2: &'b str, default: &'static str) -> &'a str
where
    'b: 'a,
{
    let s1_len = s1.len();
    let s2_len = s2.len();
    if s1.is_empty() && s2.is_empty() {
        default
    } else if s1_len > s2_len {
        s1
    } else {
        s2
    }
}
