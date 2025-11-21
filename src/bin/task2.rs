// Task: Implement a FileHandle with Drop trait to understand RAII and automatic cleanup
//
// This task demonstrates:
// - The Drop trait for automatic resource cleanup
// - How scope affects when Drop is called
// - The difference between methods that consume self vs borrow &self or &mut self
// - RAII (Resource Acquisition Is Initialization) pattern in Rust
// - How moving a value affects when Drop is called
//
// Key Learning: The Drop trait provides deterministic cleanup of resources when they
// go out of scope. Understanding when drop() is called based on scope and ownership
// is crucial for managing resources properly.

#[derive(Debug)]
struct FileHandle {
    filename: String,
    is_open: bool,
}
impl FileHandle {
    fn new(filename: String) -> Self {
        FileHandle {
            filename,
            is_open: true,
        }
    }

    fn read(&self) -> String {
        format!("Read file {}", self.filename)
    }

    fn write(&mut self, content: &str) {
        // simulates writing , return nothing here
    }

    fn close(self) {
        // consumes file handle
    }

    fn close_borrow(&mut self) {
        self.is_open = false;
    }
}

impl Drop for FileHandle {
    fn drop(&mut self) {
        println!("Closing file: {}", self.filename)
    }
}

fn main() {
    let handle1 = FileHandle::new(String::from("file 1"));
    let r1 = handle1.read();
    println!("file 1 {}", r1);
    {
        let handle2 = FileHandle::new(String::from("file 2"));
        let r2 = handle2.read();
        println!("file 2 {}", r2);
        {
            let handle3 = FileHandle::new(String::from("file 3"));
            let r3 = handle3.read();
            println!("file 3 {} ", r3);
        } // drop for handle3 called here automatically as scope ends here
    } //  drop for handle2 called here automatically as scope ends here

    // lets see what happens when you move a FileHandle
    let handle4 = FileHandle::new(String::from("file 4"));
    let r4 = handle4.read();
    println!("file 4 {}", r4);
    handle4.close(); // handle 4 moved here so now handle4 is no longer owner of that file
    // and drop will be called automatically here even if its in scope.

    let mut handle5 = FileHandle::new(String::from("file 5"));
    let r5 = handle5.read();
    println!("file 5 {}", r5);
    handle5.close_borrow(); // here its not taking ownership so drop will not be called

    println!("handle 5 {:?}", handle5);
} // drop for handle1 and handle 5 called here automatically as scope ends here
