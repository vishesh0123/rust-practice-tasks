// Task: Raw Pointers and Aliasing Rules
//
// This task demonstrates:
// - Creating raw pointers with &raw const and &raw mut
// - Dereferencing raw pointers in unsafe blocks
// - Why Rust allows simultaneous *const and *mut pointers to the same location
// - The distinction between reference aliasing rules and raw pointer semantics
// - How the "danger zone" is at dereference, not at pointer creation
//
// Key Learning: Raw pointers defer responsibility to the programmer at the point of use (dereference), not at creation. Unlike references, multiple raw pointers can coexist to the same memory because their safety is verified during unsafe dereferencing, not at creation.

fn main() {
    let mut value = 42;
    let const_ptr = &raw const value;
    let mut_ptr = &raw mut value;
    println!("const ptr {:p}", const_ptr);
    println!("mut ptr {:p}", mut_ptr);

    unsafe {
        println!("const ptr deref : {}", *const_ptr);
        println!("mut ptf deref : {}", *mut_ptr);
        *mut_ptr = 100;
        println!("mut ptf deref : {}", *mut_ptr);
    }

    println!("const ptr {:p}", const_ptr);
    println!("mut ptr {:p}", mut_ptr);

   //  Why does Rust allow creating both *const and *mut pointers to the same
   // location simultaneously, when it forbids & and &mut to coexist?

    //    References (& and &mut) are compile-time contracts that the borrow checker enforces. When you have &mut T, the compiler
    //    guarantees no other access exists — it uses this for optimization (no aliasing means aggressive optimization is safe).

    //   Raw pointers are opt-out of the contract entirely. By creating raw pointers, you're telling Rust: "I will manually
    //   ensure no aliasing violations occur." The "danger zone" isn't creation — it's dereference. Creating a pointer is just
    //   storing an address. Dereferencing is when you actually access memory, and that's where data races, use-after-free, and
    //   aliasing violations manifest.

    //   The key insight: Raw pointers defer responsibility to the programmer at the point of use, not at the point of creation.
}
