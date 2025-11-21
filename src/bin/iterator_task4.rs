// Task: Imperative vs Iterator Programming Paradigms
//
// This task demonstrates:
// - Side-by-side comparison of imperative and functional approaches
// - Converting nested loops to flat_map() for cartesian products
// - Using fold() instead of manual accumulation with mutable state
// - Replacing multi-step filtering chains with functional pipelines
// - Converting character-level operations using functional methods
// - Understanding when to use iterator methods vs imperative code
// - Performance equivalence between functional and imperative styles
//
// Key Learning: Iterator-based code expresses intent more clearly than imperative loops while often producing equally efficient machine code, making it the preferred Rust idiom for most data transformations.

use std::collections::HashMap;

fn main() {}

pub fn find_large_even_numbers_imperative(numbers: &[i32]) -> Vec<i32> {
    let mut result = Vec::new();
    for num in numbers {
        if *num > 10 && *num % 2 == 0 {
            result.push(*num);
        }
    }
    result
}

pub fn find_large_even_numbers_iterator(numbers: &[i32]) -> Vec<i32> {
    numbers
        .iter()
        .filter(|n| **n > 10 && **n % 2 == 0)
        .copied()
        .collect()
}

pub fn sum_of_squares_imperative(numbers: &[i32]) -> i32 {
    let mut sum = 0;
    for num in numbers {
        let square = num * num;
        sum += square;
    }
    sum
}

pub fn sum_of_squares_iterator(numbers: &[i32]) -> i32 {
    numbers.iter().map(|n| n * n).sum()
}

pub fn sum_of_squares_iterator1(numbers: &[i32]) -> i32 {
    numbers.iter().fold(0, |acc, num| acc + (num * num))
}

pub fn all_pairs_imperative(list1: &[i32], list2: &[i32]) -> Vec<(i32, i32)> {
    let mut pairs = Vec::new();
    for &a in list1 {
        for &b in list2 {
            pairs.push((a, b));
        }
    }
    pairs
}

pub fn all_pairs_iterator(list1: &[i32], list2: &[i32]) -> Vec<(i32, i32)> {
    list1
        .iter()
        .flat_map(|e| list2.iter().map(|e2| (*e, *e2)))
        .collect()
}

pub fn word_frequency_imperative(words: &[String]) -> HashMap<String, usize> {
    let mut freq_map = HashMap::new();
    for word in words {
        let count = freq_map.entry(word.clone()).or_insert(0);
        *count += 1;
    }
    freq_map
}

pub fn word_frequency_iterator(words: &[String]) -> HashMap<String, usize> {
    words
        .iter()
        .fold(HashMap::<String, usize>::new(), |mut acc, word| {
            *acc.entry(word.clone()).or_insert(0) += 1;
            acc
        })
}

pub fn find_first_palindrome_imperative(words: &[String]) -> Option<String> {
    for word in words {
        let reversed: String = word.chars().rev().collect();
        if word == &reversed {
            return Some(word.clone());
        }
    }
    None
}

pub fn find_first_palindrome_iterator(words: &[String]) -> Option<String> {
    words
        .iter()
        .find(|word| {
            let itr = word.chars();
            itr.clone().eq(itr.rev())
        })
        .cloned()
}

pub fn process_data_imperative(data: &[i32]) -> Vec<String> {
    let mut filtered = Vec::new();

    // Step 1: Filter positive numbers
    for &num in data {
        if num > 0 {
            filtered.push(num);
        }
    }

    // Step 2: Square them
    let mut squared = Vec::new();
    for num in &filtered {
        squared.push(num * num);
    }

    // Step 3: Keep only those divisible by 3
    let mut divisible = Vec::new();
    for num in &squared {
        if num % 3 == 0 {
            divisible.push(*num);
        }
    }

    // Step 4: Convert to strings
    let mut result = Vec::new();
    for num in &divisible {
        result.push(format!("Number: {}", num));
    }

    result
}

pub fn process_data_iterator(data: &[i32]) -> Vec<String> {
    data.iter()
        .filter(|d| **d > 0)
        .map(|d| d * d)
        .filter(|d| *d % 3 == 0)
        .map(|d| format!("Number: {}", d))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_find_large_even_number() {
        let numbers = vec![5, 12, 8, 20, 3, 15, 22];
        let result_imp = find_large_even_numbers_imperative(&numbers);
        let result_iter = find_large_even_numbers_iterator(&numbers);
        println!("Challenge 1:");
        println!("  Imperative: {:?}", result_imp);
        println!("  Iterator:   {:?}", result_iter);
        assert_eq!(result_imp, result_iter);
    }

    #[test]
    fn test_sum_of_squares() {
        let numbers = vec![5, 12, 8, 20, 3, 15, 22];
        let result_imp = sum_of_squares_imperative(&numbers);
        let result_iter = sum_of_squares_iterator(&numbers);
        let result_iter1 = sum_of_squares_iterator1(&numbers);
        println!("Challenge 2:");
        println!("  Imperative: {:?}", result_imp);
        println!("  Iterator:   {:?}", result_iter);
        println!("  Iterator1:   {:?}", result_iter1);
        assert_eq!(result_imp, result_iter);
        assert_eq!(result_iter, result_iter1);
    }

    #[test]
    fn test_all_pairs() {
        let list1 = vec![1, 2, 3];
        let list2 = vec![4, 5];
        let result_imp = all_pairs_imperative(&list1, &list2);
        let result_iter = all_pairs_iterator(&list1, &list2);
        println!("Challenge 3:");
        println!("  Imperative: {:?}", result_imp);
        println!("  Iterator:   {:?}", result_iter);
        assert_eq!(result_imp, result_iter);
    }

    #[test]
    fn test_word_frequency() {
        let words = vec![
            "apple".to_string(),
            "banana".to_string(),
            "apple".to_string(),
            "orange".to_string(),
            "banana".to_string(),
            "apple".to_string(),
        ];
        let result_imp = word_frequency_imperative(&words);
        let result_iter = word_frequency_iterator(&words);
        println!("Challenge 4:");
        println!("  Imperative: {:?}", result_imp);
        println!("  Iterator:   {:?}", result_iter);
        assert_eq!(result_imp, result_iter);
    }

    #[test]
    fn test_find_first_palindrome() {
        let words = vec![
            "hello".to_string(),
            "world".to_string(),
            "level".to_string(),
            "rust".to_string(),
            "madam".to_string(),
        ];
        let result_imp = find_first_palindrome_imperative(&words);
        let result_iter = find_first_palindrome_iterator(&words);
        println!("Challenge 5:");
        println!("  Imperative: {:?}", result_imp);
        println!("  Iterator:   {:?}", result_iter);
        assert_eq!(result_imp, result_iter);
    }

    #[test]
    fn test_process_data() {
        let data = vec![5, -3, 12, 8, -1, 20, 3, 15, -7, 22];
        let result_imp = process_data_imperative(&data);
        let result_iter = process_data_iterator(&data);
        println!("Challenge 6:");
        println!("  Imperative: {:?}", result_imp);
        println!("  Iterator:   {:?}", result_iter);
        assert_eq!(result_imp, result_iter);
    }
}
