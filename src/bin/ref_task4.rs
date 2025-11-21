// Task: Builder Pattern with Mutable References
//
// This task demonstrates:
// - The Builder pattern for constructing complex objects
// - Method chaining using mutable references
// - Returning &mut Self to enable fluent API design
// - Optional configuration fields and flexible construction
// - Encapsulation of configuration logic
//
// Key Learning: The Builder pattern combined with mutable references allows fluent, readable object construction while maintaining flexibility and extensibility.

#[derive(Debug, Default, Clone)]
struct Config {
    host: String,
    port: u16,
    timeout: u64,
    retries: u32,
}

#[derive(Debug, Default, Clone)]
struct ConfigBuilder {
    config: Config,
}
impl ConfigBuilder {
    fn new() -> Self {
        ConfigBuilder::default()
    }

    fn host(&mut self, host: &str) -> &mut Self {
        self.config.host = host.to_string();
        self
    }

    fn port(&mut self, port: u16) -> &mut Self {
        self.config.port = port;
        self
    }

    fn timeout(&mut self, timeout: u64) -> &mut Self {
        self.config.timeout = timeout;
        self
    }

    fn retries(&mut self, retries: u32) -> &mut Self {
        self.config.retries = retries;
        self
    }

    fn build(&self) -> Config {
        self.config.clone()
    }
}

fn main() {
    let builder = ConfigBuilder::new()
        .host("localhost")
        .port(1000)
        .timeout(30)
        .build();

    println!("builder {:?}", builder);

    let builder2 = ConfigBuilder::new()
        .host("1.11.1.1")
        .port(2000)
        .timeout(80)
        .retries(5)
        .build();
    println!("builder 2 {:?}", builder2);
}
