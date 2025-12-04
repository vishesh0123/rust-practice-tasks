// Task: Splitting Mutable Slices with Raw Pointers
//
// This task demonstrates:
// - Why safe mutable slicing requires unsafe code under the hood
// - Violating the borrow checker's rules safely through manual verification
// - The split_at_mut pattern: creating two non-overlapping mutable references
// - Pointer arithmetic validation before dereferencing
// - From_raw_parts_mut for reconstructing mutable slices from raw pointers
// - Error handling strategies for unsafe functions (panic vs Option)
// - Proper SAFETY documentation for complex unsafe patterns
//
// Key Learning: The borrow checker cannot understand that two slices created from a single mutable reference are non-overlapping in memory. Raw pointers let us prove this manually, which is why split_at_mut is a fundamental building block in safe abstractions like iterators and sorting.

fn main() {
    let mut data = [1, 2, 3, 4, 5, 6];
    let len = data.len();
    let split_at_3 = split_at_mut(&mut data, 3);
    println!("split at index 3 {:?}", split_at_3);
    let split_at_0 = split_at_mut(&mut data, 0);
    println!("split at index 0: {:?}", split_at_0);
    let split_at_len = split_at_mut(&mut data, len);
    println!("split at len: {:?}", split_at_len);
}

fn split_at_mut<T>(slice: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = slice.len();
    if mid > len {
        panic!("mid > len [cannot split at position more than the slice length]");
    }
    let ptr = slice.as_mut_ptr();
    // SAFETY: We have checked that mid <= len, so both slices are valid.
    // Pointers are valid as they come from a valid slice.
    // lifetimes are correct as  both resulting slices are derived from the original slice
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn split_at_mut_checked<T>(slice: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])> {
    let len = slice.len();
    if mid > len {
        return None;
    }
    let ptr = slice.as_mut_ptr();
    unsafe {
        Some((
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        ))
    }
}
