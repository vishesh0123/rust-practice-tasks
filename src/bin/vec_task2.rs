fn main() {
    let vec = vec![85, 90, 78, 92, 88, 5, 8, 9, 6, 3, 0, 5, 6, 9, 4, 2, 1];
    let mut grade_book = GradeBook::new();
    for grade in vec {
        grade_book.add_grade(grade);
    }
    grade_book.print_gradebook();
    grade_book.apply_curve(5);
    grade_book.print_gradebook();

    // will fail
    // let first = &grade_book.grades[0];
    // grade_book.apply_curve(5);
    // println!("{}", first);
    println!("passing grades count {}", grade_book.count_passing(5));
}

#[derive(Debug)]
struct GradeBook {
    grades: Vec<i32>,
}

impl GradeBook {
    fn new() -> Self {
        Self { grades: Vec::new() }
    }
    fn add_grade(&mut self, grade: i32) {
        self.grades.push(grade);
    }
    fn apply_curve(&mut self, bonus: i32) {
        for i in self.grades.iter_mut() {
            *i += bonus;
        }
    }
    fn get_average(&self) -> f64 {
        let mut sum = 0;
        for i in &self.grades {
            sum += *i;
        }
        sum as f64 / self.grades.len() as f64
    }
    fn count_passing(&self, passing_grade: i32) -> usize {
        let mut count = 0;
        for i in &self.grades {
            if *i >= passing_grade {
                count += 1;
            }
        }
        count
    }
    fn print_gradebook(&self) {
        println!("{:?}\n Average {}\n", self, self.get_average());
    }
}
