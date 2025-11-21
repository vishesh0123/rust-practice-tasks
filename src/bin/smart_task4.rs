// Task: Manual reference counting implementation
//
// This task demonstrates:
// - Implementing reference counting manually with raw pointers
// - Managing reference counts in Drop trait
// - Manual memory management and deallocation
// - Unsafe code for low-level pointer manipulation
//
// Key Learning: Reference counting allows multiple owners to share the same data. This manual implementation shows how reference counts are incremented on clone and decremented on drop, with actual deallocation only when the count reaches zero.

use std::{fmt::Debug, ops::Deref};

fn main() {
    let rc = RefCountedBox::new(2, "2".to_string());
    let rc1 = rc.clone_ref();
    let rc2 = rc.clone_ref();
    let rc3 = rc.clone_ref();
    rc.print();
    rc1.print();
    rc2.print();
    rc3.print();
}

// we are using refcount as raw pointer to ref counter on heap because lets say if we use just usize for ref count
// we need to take mut ref of RefCountedBox itself to update counter thats not what we want. we should be able to update counter
// independently
#[derive(Debug)]
struct RefCountedBox<T> {
    data: *mut T,
    ref_count: *mut usize,
    id: String,
}

impl<T> Deref for RefCountedBox<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        unsafe { &*self.data }
    }
}

impl<T> Drop for RefCountedBox<T> {
    fn drop(&mut self) {
        unsafe {
            *self.ref_count -= 1;
            println!(
                "Dropping id: {}, remaining refs: {}",
                self.id, *self.ref_count
            );
            if *self.ref_count == 0 {
                drop(Box::from_raw(self.data));
                drop(Box::from_raw(self.ref_count));
                println!("Actually freed memory!");
            }
        }
    }
}

impl<T: Debug> RefCountedBox<T> {
    fn new(value: T, id: String) -> Self {
        Self {
            data: Box::into_raw(Box::new(value)),
            ref_count: Box::into_raw(Box::new(1_usize)),
            id,
        }
    }

    fn print(&self) {
        println!("{:?}", self);
    }

    fn clone_ref(&self) -> Self {
        unsafe {
            *self.ref_count += 1;
        }
        Self {
            data: self.data,
            ref_count: self.ref_count,
            id: format!("{}-clone", self.id),
        }
    }
}
