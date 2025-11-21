// Task: State Machine Pattern with Enums
//
// This task demonstrates:
// - Using enums to represent different states in a system
// - State transitions based on current state and input
// - Storing data specific to each state
// - Complex state machines with multiple variants and data
// - Conditional logic within match expressions for state transitions
// - Handling invalid operations based on current state
// - Real-world application: connection state management
//
// Key Learning: Enums are ideal for implementing state machines because they can represent a fixed set of states with unique data for each, and match expressions ensure all states are handled explicitly.

fn main() {
    let mut conn = Connection::new("example.com".to_string());

    conn.connect();
    println!("{}", conn.describe());

    conn.connect();
    println!("{}", conn.describe());

    conn.connect();
    println!("{}", conn.describe());

    conn.connect();
    println!("{}", conn.describe());

    conn.simulate_error("Timeout".to_string());
    println!("{}", conn.describe());

    conn.connect();
    println!("{}", conn.describe());

    conn.disconnect();
    println!("{}", conn.describe());
}
enum ConnectionState {
    Disconnected,
    Connecting { attempt: u32 },
    Connected { session_id: String, duration: u64 },
    Error { message: String, retry_count: u32 },
}

struct Connection {
    state: ConnectionState,
    host: String,
}

impl Connection {
    fn new(host: String) -> Self {
        Self {
            state: ConnectionState::Disconnected,
            host,
        }
    }
    fn connect(&mut self) {
        match self.state {
            ConnectionState::Disconnected => {
                self.state = ConnectionState::Connecting { attempt: 1 }
            }
            ConnectionState::Connecting { attempt } => {
                if attempt == 3 {
                    self.state = ConnectionState::Connected {
                        session_id: "23".to_string(),
                        duration: 5,
                    }
                } else {
                    self.state = ConnectionState::Connecting {
                        attempt: attempt + 1,
                    }
                }
            }
            ConnectionState::Connected {
                session_id: _,
                duration: _,
            } => {
                println!("already connected!!");
            }
            ConnectionState::Error {
                message: _,
                retry_count,
            } => {
                if retry_count < 3 {
                    self.state = ConnectionState::Connecting {
                        attempt: retry_count + 1,
                    }
                }
            }
        }
    }
    fn disconnect(&mut self) {
        self.state = ConnectionState::Disconnected;
    }
    fn simulate_error(&mut self, msg: String) {
        self.state = ConnectionState::Error {
            message: msg,
            retry_count: 0,
        }
    }
    fn describe(&self) -> String {
        match &self.state {
            ConnectionState::Disconnected => format!("Disconnected from {}", self.host),
            ConnectionState::Connecting { attempt } => {
                format!("Connecting to {} (attempt {})", self.host, attempt)
            }
            ConnectionState::Connected {
                session_id,
                duration,
            } => format!(
                "Connected to {} with session {} for {} seconds",
                self.host, session_id, duration
            ),
            ConnectionState::Error {
                message,
                retry_count,
            } => format!(
                "Error connecting to {}: {} (retry count {})",
                self.host, message, retry_count
            ),
        }
    }
}
