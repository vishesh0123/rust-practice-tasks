// Task: Custom Iterator Adapters with Closures
//
// This task demonstrates:
// - Creating custom iterator adapters (map, inspect, take_while) that accept closures
// - Implementing the Iterator trait to create composable iterator chains
// - Using FnMut trait bounds for closures that adapt iterator values
// - How closures are stored and called within custom iterator structs
// - Chaining multiple custom iterator adapters together using trait methods
// - Understanding order of operations: map then take_while produces different results than take_while then map
//
// Key Learning: Custom iterator adapters encapsulate closure logic into reusable components,
// enabling lazy evaluation and composable, chainable transformations on data.

use num_traits::ToPrimitive;

fn main() {
    // Part 1: MapIterator
    let nums = vec![1, 2, 3, 4, 5];
    let squared: Vec<_> = MapIterator::new(nums.into_iter(), |x| x * x).collect();
    // its similar to nums.map(func).collect()
    println!("Squared: {:?}", squared); // [1, 4, 9, 16, 25]

    // Part 2: InspectIterator
    let _: Vec<_> = InspectIterator::new(vec![1, 2, 3].into_iter(), |x| {
        println!("Processing: {}", x);
    })
    .collect();

    // Part 3: TakeWhileIterator
    let nums = 1..; // infinite iterator
    let result: Vec<_> = TakeWhileIterator::new(nums, |&x| x < 5).collect();
    println!("Result: {:?}", result); // [1, 2, 3, 4]

    // Part 4: Chain them together!
    let nums = 1..10;
    let _: Vec<_> = nums
        .custom_map(|x| x * 2)
        .custom_take_while(|&x| x < 5)
        .custom_inspect(|x| {
            println!("Processing: {}", x);
        })
        .collect();

    // cant use this way inspect in between
    // let nums = 1..10;
    // let _: Vec<_> = nums
    //     .custom_map(|x| x * 2)
    //     .custom_inspect(|x| {
    //         println!("Processing: {}", x);
    //     })
    //     .custom_take_while(|&x| x < 5)
    //     .collect();

    // this way works if map returns iterator with different type
    let nums = 1..10;
    let _: Vec<_> = nums
        .custom_map(|x| x.to_i128().unwrap())
        .custom_take_while(|&x| x < 5)
        .custom_inspect(|x| {
            println!("Processing: {}", x);
        })
        .collect();
}

trait MyCustomIterator: Iterator {
    fn custom_map<B>(self, func: impl FnMut(Self::Item) -> B) -> impl Iterator<Item = B>;

    fn custom_inspect(self, func: impl FnMut(Self::Item) -> ()) -> impl Iterator<Item = ()>;

    fn custom_take_while(
        self,
        func: impl FnMut(&Self::Item) -> bool,
    ) -> impl Iterator<Item = Self::Item>;
}

impl<T> MyCustomIterator for T
where
    T: Iterator,
{
    fn custom_map<B>(self, func: impl FnMut(Self::Item) -> B) -> impl Iterator<Item = B> {
        MapIterator::new(self, func)
    }

    fn custom_inspect(self, func: impl FnMut(Self::Item) -> ()) -> impl Iterator<Item = ()> {
        InspectIterator::new(self, func)
    }

    fn custom_take_while(
        self,
        func: impl FnMut(&Self::Item) -> bool,
    ) -> impl Iterator<Item = Self::Item> {
        TakeWhileIterator::new(self, func)
    }
}

struct MapIterator<I, F> {
    iter: I,
    func: F,
}

impl<I, F, A, B> MapIterator<I, F>
where
    F: FnMut(A) -> B,
    I: Iterator<Item = A>,
{
    fn new(iter: I, func: F) -> Self {
        Self { iter, func }
    }
}

impl<I, F, A, B> Iterator for MapIterator<I, F>
where
    F: FnMut(A) -> B,
    I: Iterator<Item = A>,
{
    type Item = B;
    fn next(&mut self) -> Option<Self::Item> {
        let item = self.iter.next();
        if let Some(i) = item {
            Some((self.func)(i))
        } else {
            None
        }
    }
}

struct InspectIterator<I, F> {
    iter: I,
    func: F,
}

impl<I, F, A> InspectIterator<I, F>
where
    F: FnMut(A) -> (),
    I: Iterator<Item = A>,
{
    fn new(iter: I, func: F) -> Self {
        Self { iter, func }
    }
}

impl<I, F, A> Iterator for InspectIterator<I, F>
where
    F: FnMut(A) -> (),
    I: Iterator<Item = A>,
{
    type Item = ();
    fn next(&mut self) -> Option<Self::Item> {
        let item = self.iter.next();
        if let Some(i) = item {
            Some((self.func)(i))
        } else {
            None
        }
    }
}

struct TakeWhileIterator<I, F> {
    iter: I,
    func: F,
}

impl<I, F, A> TakeWhileIterator<I, F>
where
    F: FnMut(&A) -> bool,
    I: Iterator<Item = A>,
{
    fn new(iter: I, func: F) -> Self {
        Self { iter, func }
    }
}

impl<I, F, A> Iterator for TakeWhileIterator<I, F>
where
    F: FnMut(&A) -> bool,
    I: Iterator<Item = A>,
{
    type Item = A;
    fn next(&mut self) -> Option<Self::Item> {
        let item = self.iter.next();
        if let Some(i) = item {
            if (self.func)(&i) { Some(i) } else { None }
        } else {
            None
        }
    }
}
