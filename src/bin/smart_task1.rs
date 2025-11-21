fn main() {
    let mut tree = BinaryTree::<i32>::new();
    let a = [5, 3, 7, 1, 9];
    for i in a.iter() {
        tree.insert(*i);
    }
    println!("{:#?}", tree);
    println!("contains 7 {}", tree.contains(7));
    println!("contains 4 {}", tree.contains(4));
}

#[derive(Debug)]
enum BinaryTree<T> {
    Node {
        value: T,
        left: Box<BinaryTree<T>>,
        right: Box<BinaryTree<T>>,
    },
    Empty,
}

impl<T> BinaryTree<T> {
    fn new() -> Self {
        Self::Empty
    }
}

impl<T: PartialOrd> BinaryTree<T> {
    fn insert(&mut self, value: T) {
        match self {
            Self::Empty => {
                *self = BinaryTree::Node {
                    value,
                    left: Box::new(BinaryTree::Empty),
                    right: Box::new(BinaryTree::Empty),
                }
            }
            Self::Node {
                value: node_value,
                left,
                right,
            } => {
                if value <= *node_value {
                    left.insert(value);
                } else {
                    right.insert(value);
                }
            }
        }
    }
    fn contains(&self, value: T) -> bool {
        match self {
            Self::Empty => false,
            Self::Node {
                value: node_value,
                left,
                right,
            } => {
                if value == *node_value {
                    true
                } else if value < *node_value {
                    left.contains(value)
                } else {
                    right.contains(value)
                }
            }
        }
    }
}
