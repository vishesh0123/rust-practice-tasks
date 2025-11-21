// Task: Implement a type-state pattern for a network Connection
//
// This task demonstrates:
// - Type-state pattern using generic phantom types
// - Compile-time guarantees of state transitions
// - How the type system can prevent invalid operations at compile time
// - Consuming self to enforce state transitions
// - Implementing different methods for different type states
//
// Key Learning: The type-state pattern uses Rust's type system to encode state
// machines at compile time. This prevents calling methods on objects in the wrong
// state (e.g., can't send_data() before authentication), catching bugs at compile time.

struct Disconnected;

#[derive(Debug)]
struct Connected;
struct Authenticated;

#[derive(Debug)]
struct Connection<State> {
    state: State,
}

impl Connection<Disconnected> {
    fn connect(self) -> Connection<Connected> {
        println!("connected");
        Connection { state: Connected }
    }

    fn new() -> Connection<Disconnected> {
        println!("New connection created");
        Connection {
            state: Disconnected,
        }
    }
}
impl Connection<Connected> {
    fn authenticate(
        self,
        password: &str,
    ) -> Result<Connection<Authenticated>, Connection<Connected>> {
        if password == "secret" {
            println!("auth success");
            Ok(Connection {
                state: Authenticated,
            })
        } else {
            Err(self)
        }
    }
}
impl Connection<Authenticated> {
    // here in send data I have changed self to &self as ownership transfer not required , returns same state
    fn send_data(&self, data: &str) -> &Connection<Authenticated> {
        println!("send data success");
        self
    }
    fn disconnect(self) -> Connection<Disconnected> {
        println!("disconnected");
        Connection {
            state: Disconnected,
        }
    }
}

fn main() {
    let conn = Connection::<Disconnected>::new();
    // let conn = Connection::<Connected>::new(); // this will give compile time error as no new method on Connection<Connected>
    // new conn should always be created from Connection<Disconnected> as starting state

    let conn_init = conn.connect();
    // after connection is connected only authenticate can be called
    // conn_init.send_date() , disconnect()  will fail to compile here
    let conn_authenticate = conn_init
        .authenticate("secret")
        .unwrap_or_else(|x| panic!("authentication failed"));

    conn_authenticate.send_data("Hi");
    conn_authenticate.disconnect();
}
