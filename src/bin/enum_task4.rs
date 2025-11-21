// Task: Pattern Matching with if let and let else
//
// This task demonstrates:
// - The if let pattern for matching a single variant concisely
// - The let else pattern for early returns and guard clauses
// - Pattern matching with guards (if conditions)
// - Different approaches to destructuring enum variants
// - Error handling with Result<T, E>
// - Converting between enum types and primitives
//
// Key Learning: if let and let else provide ergonomic alternatives to match expressions when you need to handle specific patterns, improving code readability for common cases.

fn main() {
    //  - Create instances of all variants
    // - Test each function
    let str_val = ConfigValue::String("Hello".to_string());
    let num_val = ConfigValue::Number(150);
    let bool_val = ConfigValue::Boolean(true);
    let arr_val = ConfigValue::Array(vec!["one".to_string(), "two".to_string()]);
    let null_val = ConfigValue::Null;
    println!("get_string_or_default: {}", str_val.get_string_or_default());
    println!("parse_number: {:?}", num_val.clone().parse_number());
    println!("describe_config: {}", num_val.clone().describe_config());
    arr_val.clone().process_array();
    null_val.clone().process_array();
}

#[derive(Debug, Clone)]
enum ConfigValue {
    String(String),
    Number(i32),
    Boolean(bool),
    Array(Vec<String>),
    Null,
}

impl ConfigValue {
    fn get_string_or_default(self) -> String {
        // best to use if let if need to handle one/few cases and for all other cases there is default value
        if let ConfigValue::String(str) = self {
            return str;
        }
        String::default()
    }

    fn parse_number(self) -> Result<i32, String> {
        // let else allows return err early and allows us to use num furthur
        let ConfigValue::Number(num) = self else {
            return Err("No Number Variant".to_string());
        };
        Ok(num)
    }

    fn describe_config(self) -> String {
        match self {
            Self::Number(num) if num > 100 => format!("num is > 100"),
            other => format!("other/num < = 100 {:?}", other),
        }
    }

    fn process_array(self) {
        if let Self::Array(arr) = self {
            println!("array len is {}", arr.len());
        } else {
            println!("not an array");
        }
    }
}
