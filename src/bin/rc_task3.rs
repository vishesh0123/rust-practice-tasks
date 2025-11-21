// Task: Resource cache with Rc for shared ownership
//
// This task demonstrates:
// - Using Rc<T> in HashMap for shared resource management
// - Efficient resource sharing without duplication
// - Reference counting in cache patterns
// - Automatic cleanup when resources are no longer referenced
//
// Key Learning: Rc enables multiple parts of an application to share expensive resources like textures and sounds without duplicating them. The cache pattern with Rc allows efficient resource management where items are dropped automatically when no longer needed.

use std::{collections::HashMap, rc::Rc};

fn main() {
    let mut cache = ResourceCache::new();
    cache.load("texture1".to_string(), vec![2, 2, 2, 2, 2, 2, 6]);
    cache.load("sound1".to_string(), vec![2, 2, 5, 2, 2, 6, 0, 0, 1]);

    println!("ref count sound1 {}", cache.ref_count("sound1").unwrap()); // this itself increases count to 1 
    println!(
        "ref count texture1 {}",
        cache.ref_count("texture1").unwrap()
    );

    let user1 = cache.get("sound1").unwrap();
    let user2 = cache.get("sound1").unwrap();
    let user3 = cache.get("texture1").unwrap();
    println!("ref count sound1 {}", cache.ref_count("sound1").unwrap());
    println!(
        "ref count texture1 {}",
        cache.ref_count("texture1").unwrap()
    );
}

struct Resource {
    id: String,
    data: Vec<u8>,
}

impl Drop for Resource {
    fn drop(&mut self) {
        println!("Dropping resource with id {}", self.id);
    }
}

struct ResourceCache {
    resources: HashMap<String, Rc<Resource>>,
}

impl ResourceCache {
    fn new() -> Self {
        Self {
            resources: HashMap::new(),
        }
    }

    fn load(&mut self, id: String, data: Vec<u8>) {
        self.resources
            .insert(id.clone(), Rc::new(Resource { id, data }));
    }
    fn get(&self, id: &str) -> Option<Rc<Resource>> {
        self.resources.get(id).map(|res| Rc::clone(&res))
    }

    fn ref_count(&self, id: &str) -> Option<usize> {
        self.get(id).map(|res| Rc::strong_count(&res))
    }
}
