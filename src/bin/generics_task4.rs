// Task: Custom Generic Enum and Functional Methods
//
// This task demonstrates:
// - Generic enum definition with two type parameters (Outcome<T, E>)
// - Implementing multiple methods on generic enums
// - Functional programming with map() for result transformation
// - Functional programming with and_then() for chaining operations
// - Error handling with generic error types
// - Method chaining patterns for elegant control flow
//
// Key Learning: Generic enums enable flexible error handling and result types, while functional methods like map() and and_then() allow elegant composition of operations that may succeed or fail.

fn main() {
    let outcome = Outcome::Success::<i32, String>(10)
        .map(|res| res * 2)
        .and_then(|res| {
            if res == 0 {
                Outcome::Failure("divide by 0".to_string())
            } else {
                Outcome::Success(50 / res)
            }
        })
        .map(|res| res.to_string())
        .unwrap_or(String::from("default"));

    println!("outcome success {}", outcome);

    let outcome_failure = Outcome::Success::<i32, String>(0)
        .map(|res| res * 2)
        .and_then(|res| {
            if res == 0 {
                Outcome::Failure("divide by 0".to_string())
            } else {
                Outcome::Success(5 / res)
            }
        })
        .map(|res| res.to_string())
        .unwrap_or(String::from("default"));
    println!("Outcome Failure {}", outcome_failure);
}

enum Outcome<T, E> {
    Success(T),
    Failure(E),
}

impl<T, E> Outcome<T, E> {
    fn is_success(&self) -> bool {
        if let Outcome::Success(_) = self {
            return true;
        }
        false
    }

    fn is_failure(&self) -> bool {
        if let Outcome::Failure(_) = self {
            return true;
        }
        false
    }

    fn map<F, U>(self, f: F) -> Outcome<U, E>
    where
        F: FnOnce(T) -> U,
    {
        match self {
            Outcome::Failure(err) => Outcome::Failure(err),
            Outcome::Success(res) => Outcome::Success(f(res)),
        }
    }

    fn map_err<G, F>(self, g: G) -> Outcome<T, F>
    where
        G: FnOnce(E) -> F,
    {
        match self {
            Outcome::Success(res) => Outcome::Success(res),
            Outcome::Failure(err) => Outcome::Failure(g(err)),
        }
    }

    fn and_then<F, U>(self, f: F) -> Outcome<U, E>
    where
        F: FnOnce(T) -> Outcome<U, E>,
    {
        match self {
            Outcome::Failure(err) => Outcome::Failure(err),
            Outcome::Success(res) => f(res),
        }
    }

    fn unwrap_or(self, default: T) -> T {
        match self {
            Outcome::Failure(_) => default,
            Outcome::Success(res) => res,
        }
    }
}
