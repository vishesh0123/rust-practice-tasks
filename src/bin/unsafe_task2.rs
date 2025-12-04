// Task: Pointer Arithmetic and Lifetime Constraints
//
// This task demonstrates:
// - Pointer arithmetic using .add() for safe offset calculation
// - Creating unsafe functions with proper SAFETY documentation comments
// - Converting raw pointers to slices with from_raw_parts
// - Why unconstrained lifetimes in unsafe functions are dangerous
// - How lifetime correctness cannot be verified by the compiler with raw pointers
// - The critical importance of caller responsibility in unsafe abstractions
//
// Key Learning: When wrapping raw pointers, unconstrained lifetimes (like 'a chosen by the caller) can allow dangling pointers in safe code. The SAFETY contract must explicitly document all preconditions the caller must uphold.

fn main() {
    let mut data = [10, 20, 30, 40, 50];
    let ptr_to_data = &raw mut data[0];
    let len = data.len();
    for i in 0..len {
        unsafe { println!("data[{}] = {}", i, *ptr_to_data.add(i)) }
    }
    let sum = unsafe { sum_elements(ptr_to_data, len) };
    println!("Sum is {}", sum);

    let slice_to_data = unsafe { ptr_to_slice(ptr_to_data, len) };
    println!("slice to data: {:?}", slice_to_data);
}

/// SAFETY:
/// - `ptr` must point to a valid allocation of at least `len` contiguous i32 values
/// - The memory must be initialized and valid for reads
/// - The pointer arithmetic `ptr.add(i)` must not overflow
unsafe fn sum_elements(ptr: *const i32, len: usize) -> i32 {
    let mut sum = 0;
    for i in 0..len {
        unsafe { sum += *(ptr.add(i)) }
    }
    sum
}

/// SAFETY:
/// - `ptr` must point to `len` contiguous, initialized i32 values
/// - The memory must remain valid and not mutated for lifetime 'a
/// - `ptr` must be properly aligned for i32
unsafe fn ptr_to_slice<'a>(ptr: *const i32, len: usize) -> &'a [i32] {
    unsafe { std::slice::from_raw_parts(ptr, len) }
}
// Think carefully about the lifetime 'a
//  The lifetime 'a is completely unconstrained — it's chosen by the caller, not derived from anything. This is extremely
//  dangerous:

// The function signature promises the caller can pick any lifetime, including 'static. But the pointer might point to
//   stack memory that's about to be deallocated. You, the programmer, must ensure the returned slice doesn't outlive the
//   data.

//   This is why from_raw_parts is unsafe — the compiler cannot verify lifetime correctness.
