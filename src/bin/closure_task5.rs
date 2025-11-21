// Task: Builder Pattern with Boxed Closures
//
// This task demonstrates:
// - Using the builder pattern with method chaining for flexible object construction
// - Storing closures in Box<dyn FnOnce(...)> for dynamic, type-erased closure storage
// - Understanding why Box is necessary when closure types can't be statically inferred
// - Using FnOnce closures for configuration and transformation operations
// - Applying closures conditionally only if they were provided during builder setup
// - Creating reusable closure variables that can be passed to multiple builder instances
//
// Key Learning: Boxing closures as trait objects enables flexible builder patterns where
// different types of closures can be stored without requiring complex generic parameters.

fn main() {
    // Basic usage
    let request = RequestBuilder::new("https://api.example.com/users")
        .method("POST")
        .header("Content-Type", "application/json")
        .send();

    println!("Request: {:?}", request);

    // Using configure closure
    let request = RequestBuilder::new("https://api.example.com/data")
        .configure(|req| {
            req.headers
                .push(("X-Custom-Header".to_string(), "value".to_string()));
            req.headers
                .push(("X-Another-Header".to_string(), "value2".to_string()));
        })
        .send();

    println!("Request: {:?}", request);

    // Reusable configuration closures
    let add_auth = |req: &mut Request| {
        req.headers
            .push(("Authorization".to_string(), "Bearer token123".to_string()));
    };

    let request = RequestBuilder::new("https://api.example.com/protected")
        .method("GET")
        .configure(add_auth) // Reuse the auth closure!
        .send();

    println!("Request: {:?}", request);

    // Transform body
    let request = RequestBuilder::new("https://api.example.com/echo")
        .body("hello world")
        .transform_body(|body| body.to_uppercase())
        .send();

    println!("Request: {:?}", request);
}

#[derive(Debug)]
struct Request {
    url: String,
    method: String,
    headers: Vec<(String, String)>,
    body: Option<String>,
}

// reason why I am using Box here because in vasic setup like below we need to mention generic parameters
// for closure of configuration and transform body conf. in this compiler unable to infer generic closure params
// and in basic setup like below we are not using configure method so anyway we dont need to annotate
// types of configuration and transform body conf closure
// to support this basic and also usage with configure I found this way.
//  let request = RequestBuilder::new("https://api.example.com/users")
//         .method("POST")
//         .header("Content-Type", "application/json")
//         .send();
struct RequestBuilder {
    request: Request,
    configuration: Option<Box<dyn FnOnce(&mut Request) -> ()>>,
    transform_body_conf: Option<Box<dyn FnOnce(String) -> String>>,
}

impl RequestBuilder {
    fn new(url: &str) -> Self {
        Self {
            request: Request {
                url: url.to_string(),
                method: String::new(),
                headers: Vec::new(),
                body: None,
            },
            configuration: None,
            transform_body_conf: None,
        }
    }

    fn method(mut self, method: &str) -> Self {
        self.request.method = method.to_string();
        self
    }

    fn body(mut self, body: &str) -> Self {
        self.request.body = Some(body.to_string());
        self
    }

    fn header(mut self, key: &str, value: &str) -> Self {
        self.request
            .headers
            .push((key.to_string(), value.to_string()));
        self
    }

    fn configure(mut self, config: impl FnOnce(&mut Request) -> () + 'static) -> Self {
        self.configuration = Some(Box::new(config));
        self
    }
    fn transform_body(mut self, transformer: impl FnOnce(String) -> String + 'static) -> Self {
        self.transform_body_conf = Some(Box::new(transformer));
        self
    }
    fn send(mut self) -> Request {
        // apply configuration
        if self.configuration.is_some() {
            (self.configuration.unwrap())(&mut self.request);
        }

        if self.request.body.is_some() && self.transform_body_conf.is_some() {
            let body = self.request.body.unwrap();
            self.request.body = Some((self.transform_body_conf.unwrap())(body));
        }

        self.request
    }
}
