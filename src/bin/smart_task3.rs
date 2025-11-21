// Task: Drop trait for resource cleanup
//
// This task demonstrates:
// - Implementing the Drop trait for custom cleanup
// - Automatic resource deallocation
// - Order of dropping values (LIFO)
// - Resource acquisition and initialization pattern (RAII)
//
// Key Learning: The Drop trait is called automatically when a value goes out of scope, allowing resources like file handles to be properly cleaned up without explicit manual intervention.

fn main() {
    let mut file = FileHandle::open("main.txt");
    file.close();

    {
        let file = FileHandle::open("main_close.txt");
    } // file will be automatically closed and will be dropped here
    let mut file1 = FileHandle::open("main1.txt");
    let mut file2 = FileHandle::open("main2.txt");
    let mut file3 = FileHandle::open("main3.txt");
    // drop order file3 -> file2 -> file1 -> file
}

struct FileHandle {
    path: String,
    is_open: bool,
}

impl FileHandle {
    fn open(path: &str) -> Self {
        Self {
            path: path.to_string(),
            is_open: true,
        }
    }
    fn write(&mut self, data: &str) {
        println!("written data {}", data);
    }

    fn close(&mut self) {
        self.is_open = false;
    }
}

impl Drop for FileHandle {
    fn drop(&mut self) {
        if self.is_open {
            println!("WARNING , File is open!!. Path : {}", self.path);
        }
        self.is_open = false;
        println!("Cleaning Up Filehandle for {}", self.path);
    }
}
