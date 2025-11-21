// Task: HTTP Methods and Status Codes with Enum Variants
//
// This task demonstrates:
// - Simple enum variants with different data types
// - Enum variants containing single and multiple values
// - Implementing methods on enums using impl blocks
// - Using match expressions to handle all enum variants
// - Converting enum variants to human-readable strings
//
// Key Learning: Enums provide a type-safe way to represent a fixed set of related values, and impl blocks allow you to attach behavior to those enum types.

fn main() {
    let meth = HttpMethod::DELETE;
    let status = HttpStatus::ServerError(8, "No Space".to_string());
    println!("method {}", meth.method_name());
    println!("status {}", status.describe_status());
}

enum HttpMethod {
    GET,
    POST,
    PUT,
    DELETE,
}

impl HttpMethod {
    fn method_name(self) -> &'static str {
        match self {
            Self::GET => "GET",
            Self::POST => "POST",
            Self::DELETE => "DELETE",
            Self::PUT => "PUT",
        }
    }
}

enum HttpStatus {
    Ok(u16),
    NotFound(String),
    ServerError(u16, String),
}

impl HttpStatus {
    fn describe_status(self) -> String {
        match self {
            Self::Ok(code) => format!("Ok with code {code}"),
            Self::NotFound(err) => format!("NotFound with Err {err}"),
            Self::ServerError(code, err) => format!("ServerError with code {code} and err {err}"),
        }
    }
}
