fn main() {
    let str = String::from("Currently Learning Ref and Borrow");
    let res = analyze_string(&str);
    println!("Orignal string : {}", str);
    println!("analysis res {:?} ", res);
}

fn analyze_string(str: &String) -> (usize, usize, bool) {
    let len = str.len();
    let num_of_words = str.split(' ').collect::<Vec<&str>>().len();
    let contains_a = str.contains('a');
    (len, num_of_words, contains_a)
}
