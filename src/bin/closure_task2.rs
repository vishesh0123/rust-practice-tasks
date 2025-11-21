// Task: Wrapping Closures in Structs with Different Trait Bounds
//
// This task demonstrates:
// - How to store closures as struct fields using generic trait bounds
// - Creating structs that hold Fn closures for stateless validators
// - Creating structs that hold FnMut closures for stateful validators with mutable state
// - Creating structs that hold FnOnce closures for one-time-use validators
// - Using PhantomData to maintain generic type information without storing the actual type
// - Implementing different method signatures (.validate() vs .validate_mut()) based on trait bounds
//
// Key Learning: By wrapping closures in structs with appropriate trait bounds, you can create
// flexible, reusable validator patterns that enforce whether the closure can be called multiple times, mutates state, or consumes data.

use std::marker::PhantomData;

fn main() {
    let email_validator = SimpleValidator::new(|email: &str| email.contains('@'));
    println!("Valid: {}", email_validator.validate("user@example.com"));
    println!("Valid: {}", email_validator.validate("invalid"));

    let mut count = 0;
    let mut attempt_validator = StatefulValidator::new(|email: &str| {
        if count >= 3 {
            return Err("TOO MANY ATTEMPTS".to_string());
        }
        if email.contains('@') {
            Ok(true)
        } else {
            count += 1;
            Ok(false)
        }
    });
    println!("Valid: {:?}", attempt_validator.validate("invalid"));
    println!("Valid: {:?}", attempt_validator.validate("invalid"));
    println!("Valid: {:?}", attempt_validator.validate("invalid"));
    println!("Valid: {:?}", attempt_validator.validate("invalid"));
    println!("Count: {}",count);

    let oneshot = OneShotValidator::new(|email: String| {
        if email.contains('@') {
            true
        } else {
            drop(email);
            false
        }
    });
    let string_validate = "invalid".to_string();
    println!("Valid: {:?}", oneshot.validate(string_validate));
}

struct OneShotValidator<T, F>
where
    F: FnOnce(T) -> bool,
{
    closure: F,
    _marker: PhantomData<T>,
}

impl<T, F> OneShotValidator<T, F>
where
    F: FnOnce(T) -> bool,
{
    fn new(f: F) -> Self {
        Self {
            closure: f,
            _marker: PhantomData::default(),
        }
    }

    fn validate(self, value: T) -> bool {
        (self.closure)(value)
    }
}

struct StatefulValidator<T, F>
where
    F: FnMut(T) -> Result<bool, String>,
{
    closure: F,
    _marker: PhantomData<T>,
}

impl<T, F> StatefulValidator<T, F>
where
    F: FnMut(T) -> Result<bool, String>,
{
    fn new(f: F) -> Self {
        Self {
            closure: f,
            _marker: PhantomData::default(),
        }
    }

    fn validate(&mut self, value: T) -> Result<bool, String> {
        (self.closure)(value)
    }
}

struct SimpleValidator<T, F>
where
    F: Fn(T) -> bool,
{
    closure: F,
    _marker: PhantomData<T>,
}

impl<T, F> SimpleValidator<T, F>
where
    F: Fn(T) -> bool,
{
    fn new(f: F) -> Self {
        Self {
            closure: f,
            _marker: PhantomData::default(),
        }
    }

    fn validate(&self, value: T) -> bool {
        (self.closure)(value)
    }
}
