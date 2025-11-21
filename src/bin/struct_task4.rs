fn main() {
    let builder = ServerBuilder::new();
    let server1 = builder
        .host("localhost".to_string())
        .port(8000)
        .max_connections(20)
        .timeout(10)
        .enable_tls()
        .build()
        .unwrap();
    server1.print_server();
    // let builder = ServerBuilder::new();
    // let server2 = builder.host("12.5.6.3".to_string()).build().unwrap(); // this should fail
}

#[derive(Debug)]
struct Server {
    host: String,
    port: u16,
    max_connections: u32,
    timeout_seconds: u64,
    tls_enabled: bool,
}

impl Server {
    fn print_server(&self) {
        println!("{:?}", self);
    }
}

#[derive(Debug)]
struct ServerBuilder {
    host: Option<String>,
    port: Option<u16>,
    max_connections: Option<u32>,
    timeout_seconds: Option<u64>,
    tls_enabled: Option<bool>,
}

impl ServerBuilder {
    fn new() -> Self {
        Self {
            host: None,
            port: None,
            max_connections: None,
            timeout_seconds: None,
            tls_enabled: None,
        }
    }

    fn host(mut self, host: String) -> Self {
        self.host = Some(host);
        self
    }
    fn port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }
    fn max_connections(mut self, max: u32) -> Self {
        self.max_connections = Some(max);
        self
    }
    fn timeout(mut self, seconds: u64) -> Self {
        self.timeout_seconds = Some(seconds);
        self
    }
    fn enable_tls(mut self) -> Self {
        self.tls_enabled = Some(true);
        self
    }
    fn build(mut self) -> Result<Server, String> {
        if self.host.is_none() {
            return Err("Host is not set".to_string());
        }
        if self.port.is_none() {
            return Err("Port is not set".to_string());
        }
        if self.max_connections.is_none() {
            self.max_connections = Some(100);
        }
        if self.timeout_seconds.is_none() {
            self.timeout_seconds = Some(30);
        }
        if self.tls_enabled.is_none() {
            self.tls_enabled = Some(false);
        }
        Ok(Server {
            host: self.host.unwrap(),
            port: self.port.unwrap(),
            max_connections: self.max_connections.unwrap(),
            timeout_seconds: self.timeout_seconds.unwrap(),
            tls_enabled: self.tls_enabled.unwrap(),
        })
    }
}
