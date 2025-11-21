// Task: Slice Operations and Sliding Window Algorithm
//
// This task demonstrates:
// - Creating slices from vectors using range syntax [start..end]
// - Iterating over slice elements
// - Finding maximum values in slices with error handling
// - Summing elements within a slice
// - Implementing sliding window pattern for data processing
// - Using Option types to handle edge cases
//
// Key Learning: Slices enable efficient data processing by allowing functions to work with portions of collections, and the sliding window pattern shows how to combine slices for complex data analysis tasks.

use std::ops::{Add, Sub};

fn main() {
    let vec = vec![5, 6, -8, 9, 1, 2, 7, 8, 1, 2, -2, 8, 5, 5, 8, 6, 4, 5];
    let sum = sum_slices(&vec[2..8]);
    println!("Sum of slice [2..8]: {}", sum);
    let max = find_max(&vec[3..10]).unwrap();
    println!("Max of slice [3..10]: {}", max);
    let sliding_max = sliding_window_max(&vec, 4);
    println!("Sliding window max with size 4: {:?}", sliding_max);
}
fn sum_slices(slice: &[i32]) -> i32 {
    let mut sum = 0;
    for i in slice {
        sum += i;
    }
    sum
}
fn find_max(slice: &[i32]) -> Option<i32> {
    if slice.is_empty() {
        None
    } else {
        let mut max = *slice.get(0).unwrap();
        for i in slice {
            if *i > max {
                max = *i;
            }
        }
        Some(max)
    }
}
fn sliding_window_max(nums: &[i32], window_size: usize) -> Vec<i32> {
    let len = nums.len();
    let mut vec: Vec<i32> = Vec::new();
    if len < window_size {
        return vec;
    }

    for (index, i) in (&nums[..len.sub(window_size - 1)]).iter().enumerate() {
        vec.push(find_max(&nums[index..index.add(window_size)]).unwrap());
    }
    vec
}
