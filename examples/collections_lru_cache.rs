use algoforge::collections::lru_cache::LruCache;

fn main() {
    let mut cache = LruCache::new(3);
    for (page, body) in [(1, "home"), (2, "about"), (3, "blog")] {
        cache.put(page, body);
    }
    println!(
        "order: {:?}",
        cache.iter().map(|(page, _)| *page).collect::<Vec<_>>()
    );

    println!("get 1 -> {:?}", cache.get(&1));
    if let Some((page, body)) = cache.put(4, "shop") {
        println!("evicted page {page} ({body})");
    }
    let order: Vec<i32> = cache.iter().map(|(page, _)| *page).collect();
    println!("order after insert: {order:?}");
    println!("contains 2: {}", cache.contains(&2));
}
