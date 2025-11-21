// Task: Mutable Slices and In-Place Array Manipulations
//
// This task demonstrates:
// - Creating mutable slices with &mut [T] syntax
// - Modifying slice elements directly in memory
// - Implementing in-place reversal by swapping elements
// - Using get_mut() to safely modify elements
// - Partitioning slices around a pivot value
// - Rotating slice elements left by a specified amount
// - Chunking slices for batch processing (summation)
// - Memory efficiency through in-place modifications
//
// Key Learning: Mutable slices allow efficient in-place transformations of data without copying, enabling algorithms like reversal, rotation, and partitioning to operate directly on collections with minimal memory overhead.

use std::ops::Sub;

fn main() {
    let mut vec = vec![2, 8, 6, 8, 8, 9, 0, 8, 4, 6, 7, 8, 8, 5, 5, 5, 5, 5, 5, 6];
    println!("length of vec {}", vec.len());
    println!("orignal vec: {:?}", vec);
    reverse_in_place(&mut vec[..]);
    println!("vec after reversing {:?}", vec);
    let cas = chunk_and_sum(&vec[..], 3);
    println!("vec after chunk and sum(3) {:?}", cas);
    rotate_left(&mut vec[..], 4);
    println!("vec after rotating 4 positions to left {:?}", vec);
    let pivot = partition(&mut vec[..], 6);
    println!("vec after partition with pivot 6 {:?}", vec);
    println!("pivot index {}", pivot);
}
fn reverse_in_place(slice: &mut [i32]) {
    let len = slice.len();
    let mid = len / 2;
    for i in 0..mid {
        swap(slice, i, len - i - 1);
    }
}

fn swap(slice: &mut [i32], i1: usize, i2: usize) {
    let data = *slice.get(i1).unwrap();
    let to_interchange = *slice.get(i2).unwrap();
    {
        *(slice.get_mut(i1).unwrap()) = to_interchange;
    }
    {
        *(slice.get_mut(i2).unwrap()) = data;
    }
}

fn to_be_swapped_with_index_recursive(
    start_index: usize,
    at_index: usize,
    slice_len: usize,
    position: usize,
) -> usize {
    let mut to_be_swapped_with_index = at_index + position;
    if to_be_swapped_with_index >= slice_len {
        to_be_swapped_with_index = (to_be_swapped_with_index as i32 - slice_len as i32) as usize;
    }
    if to_be_swapped_with_index < start_index {
        return to_be_swapped_with_index_recursive(
            start_index,
            to_be_swapped_with_index,
            slice_len,
            position,
        );
    }
    to_be_swapped_with_index
}

fn rotate_left(slice: &mut [i32], position: usize) {
    let len = slice.len();
    for i in 0..len.sub(1) {
        let to_be_swapped_with_index = to_be_swapped_with_index_recursive(i, i, len, position);

        swap(slice, i, to_be_swapped_with_index as usize);
    }
}
fn partition(slice: &mut [i32], pivot: i32) -> usize {
    let len = slice.len();
    for _ in 0..len.sub(1) {
        for i in 0..len.sub(1) {
            let data = *slice.get(i).unwrap();
            if data >= pivot {
                swap(slice, i, i + 1);
            }
        }
    }

    let mut pivot_index = 0;
    for i in 0..len.sub(1) {
        let data = *slice.get(i + 1).unwrap();
        if data >= pivot as i32 {
            pivot_index = i + 1;
            break;
        }
    }
    pivot_index
}
fn chunk_and_sum(slice: &[i32], chunk_size: usize) -> Vec<i32> {
    let mut vec: Vec<i32> = Vec::new();
    for chunk in slice.chunks(chunk_size) {
        let mut sum = 0;
        for i in chunk {
            sum += *i;
        }
        vec.push(sum);
    }
    vec
}
