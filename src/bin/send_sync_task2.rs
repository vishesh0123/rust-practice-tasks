use std::{
    collections::HashMap,
    hash::Hash,
    sync::{Arc, Mutex},
    thread,
};

fn main() {
    let cache = ThreadSafeCache::<i32, String>::new();
    let mut handles_write = Vec::new();
    let mut handles_read = Vec::new();
    for i in 0..5 {
        let cache1 = Arc::clone(&cache);
        let t1 = thread::spawn(move || {
            cache1.insert(i, i.to_string());
            println!("data written key: {} value {}", i, i.to_string());
        });

        let cache2 = Arc::clone(&cache);
        // reading in reverse order so that some reads fail (intentional)
        let t2 = thread::spawn(move || {
            let data = cache2.get(&(4 - i));
            println!("data read for key {} - value {:?}", 4 - i, data);
            data
        });
        handles_write.push(t1);
        handles_read.push(t2);
    }
    handles_write
        .into_iter()
        .for_each(|handle| handle.join().unwrap());

    let (total_reads, succ_reads) = handles_read
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .fold((0, 0), |mut acc, res| {
            acc.0 += 1;
            if res.is_some() {
                acc.1 += 1;
            }
            acc
        });
    println!("Total read: {}, Succ Reads {}", total_reads, succ_reads);

    // using Rc instead of Arc will result in compile error as Rc doesnt implement Send
}

struct ThreadSafeCache<K, V> {
    cache: Arc<Mutex<HashMap<K, V>>>,
}

impl<K, V> ThreadSafeCache<K, V>
where
    K: Eq + Hash + Send + Sync,
    V: Clone + Send + Sync,
{
    fn new() -> Arc<Self> {
        Arc::new(Self {
            cache: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    fn get(&self, key: &K) -> Option<V>
    where
        V: Clone,
    {
        self.cache.lock().unwrap().get(key).map(|v| v.clone())
    }

    fn insert(&self, key: K, value: V) {
        *self.cache.lock().unwrap().entry(key).or_insert(value) = value.clone();
    }

    fn contains_key(&self, key: &K) -> bool {
        self.cache.lock().unwrap().contains_key(key)
    }
}
