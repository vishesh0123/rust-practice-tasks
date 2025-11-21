use std::thread;

fn main() {
    let mut cal = Calculator {
        numbers: vec![5, 5, 9, 7, 6],
    };
    Calculator::apply_readonly(|| {
        let mut sum = 0;
        for i in cal.numbers.iter() {
            sum += i;
        }
        println!("Sum is {}", sum);
    });

    Calculator::apply_mutable(|| {
        for i in cal.numbers.iter_mut() {
            *i *= 2;
        }
    });

    println!("Updated cal {:?}", cal);

    Calculator::apply_consuming(|| {
        thread::spawn(move || println!("From thread: {:?}", cal))
            .join()
            .unwrap();
    });
}

#[derive(Debug)]
struct Calculator {
    numbers: Vec<i32>,
}

// USING Fn trait here as we are not capturing anything just using pased parameter in closure
impl Calculator {
    fn apply_readonly<F>(f: F)
    where
        F: Fn() -> (),
    {
        f()
    }
    fn apply_mutable<F>(mut f: F)
    where
        F: FnMut() -> (),
    {
        f()
    }
    fn apply_consuming<F>(f: F)
    where
        F: FnOnce() -> (),
    {
        f()
    }
}
