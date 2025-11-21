// Task: Associated Types in Traits
//
// This task demonstrates:
// - Defining associated types in traits (type Item, type Input, type Output)
// - Implementing traits with associated types for different concrete types
// - Using associated types in generic constraints to relate multiple type parameters
// - Associated types vs. generic parameters: when to use each approach
// - Accessing associated types in function signatures and bounds
//
// Key Learning: Associated types allow traits to define abstract types whose concrete form is determined by each implementing type. This enables more expressive trait designs where different implementations can have different item types while maintaining type relationships at compile time.

fn main() {
    let mut nl = NumberList {
        numbers: Vec::new(),
    };
    nl.add(12);
    nl.add(56);
    nl.add(89);

    let mut sl = StringList {
        strings: Vec::new(),
    };

    sl.add("hello".to_string());
    sl.add("get".to_string());

    let processor = DoubleProcessor;
    println!("{:?}", process_container(&nl, &processor));

    let processor = StringLengthProcessor;
    println!("{:?}", process_container(&sl, &processor));

    let list: Vec<Box<dyn Displayable>> = vec![Box::new(nl), Box::new(sl)];
    display_all(&list);
}

trait Container {
    type Item;
    fn add(&mut self, item: Self::Item);
    fn get(&self, index: usize) -> Option<&Self::Item>;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

struct NumberList {
    numbers: Vec<i32>,
}

impl Container for NumberList {
    type Item = i32;
    fn add(&mut self, item: Self::Item) {
        self.numbers.push(item);
    }
    fn get(&self, index: usize) -> Option<&Self::Item> {
        self.numbers.get(index)
    }
    fn len(&self) -> usize {
        self.numbers.len()
    }
}

struct StringList {
    strings: Vec<String>,
}

impl Container for StringList {
    type Item = String;
    fn add(&mut self, item: Self::Item) {
        self.strings.push(item);
    }
    fn get(&self, index: usize) -> Option<&Self::Item> {
        self.strings.get(index)
    }
    fn len(&self) -> usize {
        self.strings.len()
    }
}

trait Processor {
    type Input;
    type Output;
    fn process(&self, input: Self::Input) -> Self::Output;
}

struct DoubleProcessor;
impl Processor for DoubleProcessor {
    type Input = i32;
    type Output = i32;
    fn process(&self, input: Self::Input) -> Self::Output {
        input * 2
    }
}

struct StringLengthProcessor;
impl Processor for StringLengthProcessor {
    type Input = String;
    type Output = usize;
    fn process(&self, input: Self::Input) -> Self::Output {
        input.len()
    }
}

fn process_container<C, P>(container: &C, processor: &P) -> Vec<P::Output>
where
    C: Container,
    P: Processor<Input = C::Item>,
    C::Item: Clone,
{
    let len = container.len();
    let mut vec = Vec::<P::Output>::new();
    for i in 0..len {
        let item = container.get(i).unwrap();
        vec.push(processor.process(item.clone()));
    }
    vec
}

trait Displayable {
    fn display(&self) -> String;
}

impl Displayable for NumberList {
    fn display(&self) -> String {
        format!("Numbers: {:?}", self.numbers)
    }
}

impl Displayable for StringList {
    fn display(&self) -> String {
        format!("Strings: {:?}", self.strings)
    }
}

fn display_all(containers: &[Box<dyn Displayable>]) {
    for i in containers {
        println!("{}", i.display());
    }
}
