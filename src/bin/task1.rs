fn main() {
    let str = String::from("Hello"); // this doesnt implement copy trait stored in heap
    let num = 4_i32; // implements copy trait and stack only
    let is_true = true; // implements copy trait and stack only
    let collec = vec![1, 1, 1, 1]; // doesnt implement copy trait and stored in heap

    move_it(str.clone()); // moved if we do not use clone
    move_it(num); // copied
    move_it(is_true); // copied
    move_it(collec.clone()); // moved if we do not use clone

    println!("str {}", str);
    println!("num {}", num);
    println!("is true {}", is_true);
    println!("collec {:?}", collec);
}

fn move_it<T>(_param: T) {}
