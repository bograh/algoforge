use algoforge::collections::lfu_cache::LfuCache;

fn main() {
    let mut cache = LfuCache::new(2);
    let lookups = ["rust", "go", "rust", "rust", "zig", "go"];
    for word in lookups {
        let hit = cache.get(&word).copied();
        match hit {
            Some(len) => println!("hit  {word}: {len}"),
            None => {
                let len = word.len();
                println!("miss {word}: computed {len}");
                if let Some((evicted, _)) = cache.put(word, len) {
                    println!("     evicted {evicted}");
                }
            }
        }
    }
    println!("cached entries: {}", cache.len());
    println!("frequency of rust: {:?}", cache.frequency(&"rust"));
}
