use std::marker::PhantomData;

fn main() {
    let data = [10, 20, 30, 40, 50];
    let safe_slice = SafeSlice::from_slice(&data);

    println!("Length: {}", safe_slice.len());
    println!("Element at 2: {:?}", safe_slice.get(2));
    println!("Element at 10: {:?}", safe_slice.get(10)); // Should be None

    print!("All elements: ");
    for elem in safe_slice.iter() {
        print!("{} ", elem);
    }
    println!();
}

pub struct SafeSlice<'a, T> {
    ptr: *const T,
    len: usize,
    _marker: std::marker::PhantomData<&'a T>,
}

impl<'a, T> SafeSlice<'a, T> {
    fn from_slice(slice: &'a [T]) -> Self {
        Self {
            ptr: slice.as_ptr(),
            len: slice.len(),
            _marker: PhantomData,
        }
    }

    fn len(&self) -> usize {
        self.len
    }

    fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len {
            None
        } else {
            unsafe { Some(&*self.ptr.add(index)) }
        }
    }

    fn iter(&self) -> impl Iterator<Item = &T> {
        let ptr = self.ptr;
        (0..self.len).map(move |index| unsafe { &*ptr.add(index) })
    }
}

// The PhantomData<&'a T> is crucial. Explain in a comment why it's needed


// Without PhantomData<&'a T>:
//   - The struct only contains *const T and usize
//   - Neither of these "uses" the lifetime 'a in the type system's view
//   - The compiler would allow SafeSlice<'static, T> even when the data isn't 'static
//   - Dangling pointers would be possible in safe code

//   With PhantomData<&'a T>:
//   - The struct "pretends" to hold a &'a T
//   - The compiler enforces that SafeSlice cannot outlive 'a
//   - The lifetime from from_slice(slice: &'a [T]) flows through to the struct

//   This is variance: PhantomData<&'a T> makes SafeSlice covariant in 'a, meaning a SafeSlice<'long> can be used where
//   SafeSlice<'short> is expected (but not vice versa).
