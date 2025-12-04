// Task: Associated Types and Generic Trait Implementations
//
// This task demonstrates:
// - Trait associated types (type Item, type Error) and their benefits over generic parameters
// - Implementing the same trait for different types with different associated type bindings
// - The DataSource pattern: a trait that abstracts over data origins (files, ranges, etc.)
// - Using Infallible as an associated error type for fallible-proof implementations
// - Generic functions constrained by trait bounds (drain_source<S: DataSource>)
// - Accessing associated types in generic contexts (S::Item, S::Error)
// - Result types in trait methods and error handling propagation
// - Iterator-like patterns using fetch_next() and Result<Option<T>>
//
// Key Learning: Associated types enable more concise and self-documenting trait implementations than generic parameters. When a trait describes a relationship where each implementor has specific item and error types, associated types make the contract clear at the implementation site.

use std::convert::Infallible;

fn main() {
    let data = vec![
        "string1".to_string(),
        "string2".to_string(),
        "string3".to_string(),
    ];
    let fl = FileLines::new(&data);
    let range = NumberRange::new(-8..15);

    let res1 = drain_source(fl);
    let res2 = drain_source(range);
    println!("res 1 : {:?}", res1);
    println!("res 2 : {:?}", res2);
}

pub trait DataSource {
    type Item;
    type Error;
    fn source_name(&self) -> &str;
    fn fetch_next(&mut self) -> Result<Option<Self::Item>, Self::Error>;
}

#[allow(dead_code)]
pub struct FileLines<'a> {
    content: &'a [String],
    _iter: std::slice::Iter<'a, String>,
}

impl<'a> FileLines<'a> {
    fn new(content: &'a [String]) -> Self {
        Self {
            content,
            _iter: content.iter(),
        }
    }
}

impl<'a> DataSource for FileLines<'a> {
    type Item = String;
    type Error = std::io::Error;

    fn source_name(&self) -> &str {
        "FileSource"
    }

    fn fetch_next(&mut self) -> Result<Option<Self::Item>, Self::Error> {
        let Some(next) = self._iter.next() else {
            return Ok(None);
        };
        Ok(Some(next.clone()))
    }
}

struct NumberRange {
    range: std::ops::Range<i32>,
}

impl NumberRange {
    fn new(range: std::ops::Range<i32>) -> Self {
        Self { range }
    }
}

impl DataSource for NumberRange {
    type Item = i32;
    type Error = Infallible;

    fn source_name(&self) -> &str {
        "NumberRange"
    }

    fn fetch_next(&mut self) -> Result<Option<Self::Item>, Self::Error> {
        let Some(next) = self.range.next() else {
            return Ok(None);
        };
        Ok(Some(next))
    }
}

fn drain_source<S: DataSource>(mut source: S) -> Result<Vec<S::Item>, S::Error> {
    let mut data = Vec::<S::Item>::new();
    while let Some(res) = source.fetch_next()? {
        data.push(res);
    }
    Ok(data)
}
