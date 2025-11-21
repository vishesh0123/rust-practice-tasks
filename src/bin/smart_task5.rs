// Task: Custom smart pointer with deref tracking
//
// This task demonstrates:
// - Tracking dereference count with unsafe pointers
// - Implementing Deref for custom types
// - Interior mutability patterns with raw pointers
// - Cache invalidation and refresh operations
//
// Key Learning: Smart pointers can track usage patterns like dereference counts using raw pointers, allowing them to collect telemetry about how often data is accessed without requiring mutable references.

use std::{fmt::Debug, ops::Deref};

fn main() {
    let mut cache = CachedValue::new(60 * 60 * 110);
    let a: &i32 = &cache;
    let b: &i32 = &cache;
    println!("cache : {:?}", cache);
    cache.invalidate();
    cache.refresh(89 * 89 * 89);
    println!("cache : {:?}", cache);
}

struct CachedValue<T: Debug> {
    value: Box<T>,
    deref_count: *mut usize,
    dirty: bool,
}

impl<T: Debug> Debug for CachedValue<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        unsafe {
            *self.deref_count += 1;
        }
        write!(
            f,
            "CachedValue {{ value: {:?}, deref_count: {}, dirty: {} }}",
            self.value,
            unsafe { *self.deref_count },
            self.dirty
        )
    }
}

impl<T: Debug> Drop for CachedValue<T> {
    fn drop(&mut self) {
        println!("Dropping Cached value {:?}", self.value);
    }
}

impl<T: Debug> Deref for CachedValue<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        unsafe {
            *self.deref_count += 1;
        }
        &self.value
    }
}

impl<T: Debug> CachedValue<T> {
    fn new(value: T) -> Self {
        Self {
            value: Box::new(value),
            deref_count: Box::into_raw(Box::new(0)),
            dirty: false,
        }
    }

    fn invalidate(&mut self) {
        self.dirty = true;
    }

    fn refresh(&mut self, new_value: T) {
        self.value = Box::new(new_value);
    }

    fn stats(&self) -> (usize, bool) {
        let a = unsafe { *self.deref_count };
        (a, self.dirty)
    }
}
