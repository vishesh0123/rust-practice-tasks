use std::cell::RefCell;

struct Logger {
    messages: RefCell<Vec<String>>,
}

impl Logger {
    fn new() -> Self {
        Logger {
            messages: RefCell::new(Vec::new()),
        }
    }

    fn log(&self, message: &str) {
        self.messages.borrow_mut().push(message.to_string());
    }
    fn get_logs(&self) -> Vec<String> {
        self.messages.borrow().clone()
    }
    fn clear(&self) {
        self.messages.borrow_mut().clear();
    }
}

struct Service {
    logger: Logger,
}

impl Service {
    fn new() -> Self {
        Service {
            logger: Logger::new(),
        }
    }

    fn process(&self, data: &str) {
        let s1 = format!("Processing: {data}");
        let s2 = format!("Done: {data}");
        self.logger.log(&s1);
        self.logger.log(&s2);
    }
    fn get_log_count(&self) -> usize {
        self.logger.messages.borrow().len()
    }
}

fn main() {
    let service = Service::new();
    service.process("Operation 1");
    service.process("Operation 2");
    service.process("Operation 3");
    let logs = service.logger.get_logs();
    println!("logs \n {:?}", logs);
}
