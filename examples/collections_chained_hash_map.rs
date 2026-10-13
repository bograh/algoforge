use algoforge::collections::chained_hash_map::ChainedHashMap;

fn main() {
    let mut stock = ChainedHashMap::new();
    for (item, qty) in [("bolt", 120), ("nut", 75), ("washer", 40), ("gear", 8)] {
        stock.insert(item, qty);
    }
    println!("items in stock: {}", stock.len());

    if let Some(qty) = stock.get_mut(&"gear") {
        *qty -= 3;
    }
    println!("gear left: {:?}", stock.get(&"gear"));
    println!("removed nut: {:?}", stock.remove(&"nut"));
    println!("has nut now: {}", stock.contains_key(&"nut"));

    let mut names: Vec<&&str> = stock.keys().collect();
    names.sort();
    println!("keys: {names:?}");
}
