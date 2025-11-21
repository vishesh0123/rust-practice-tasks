// Task: String Slices with Lifetime Annotations and Struct Implementation
//
// This task demonstrates:
// - Defining structs with borrowed string slice references
// - Using lifetime parameters in struct definitions (&'a str)
// - Implementing methods on structs with lifetime constraints
// - Parsing text data and creating structured objects from slices
// - Using string methods like split() and lines() on slices
// - Chaining iterators to transform borrowed data
// - Returning custom iterators from struct methods
//
// Key Learning: Lifetime parameters in struct definitions ensure that borrowed data remains valid for the entire lifetime of the struct, enabling efficient zero-copy parsing and data extraction from strings.

fn main() {
    let csv_str = "mango,fruit,sweet\npapaya,fruit,sweetish\nladyfinger,vegitable,good";
    let parser = CsvParser::new(csv_str);
    for i in parser.rows() {
        println!("{:?}", i);
    }
    let row2 = parser.get_row(1).unwrap();
    println!("row 2 {:?}", row2);

    let row_2_1st_field = row2.get_field(0);
    println!("row 2 - 1st field {:?}", row_2_1st_field.unwrap());
}
#[derive(Debug)]
struct CsvRow<'a> {
    line: &'a str,
}
impl<'a> CsvRow<'a> {
    fn new(line: &'a str) -> Self {
        Self { line }
    }

    fn get_field(&self, index: usize) -> Option<&str> {
        self.line.split(',').nth(index)
    }
    fn field_count(&self) -> usize {
        self.line.split(',').count()
    }
}

#[derive(Debug)]
struct CsvParser<'a> {
    data: &'a str,
}

impl<'a> CsvParser<'a> {
    fn new(data: &'a str) -> Self {
        Self { data }
    }

    fn rows(&self) -> impl Iterator<Item = CsvRow<'a>> {
        let mut vec: Vec<CsvRow<'a>> = Vec::new();
        for i in self.data.lines() {
            vec.push(CsvRow::new(i));
        }
        vec.into_iter()
    }

    fn get_row(&self, index: usize) -> Option<CsvRow<'a>> {
        self.rows().nth(index)
    }
}
