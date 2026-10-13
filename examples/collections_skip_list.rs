use algoforge::collections::skip_list::SkipList;

fn main() {
    let mut prices: SkipList<&str, u32> = SkipList::new();
    for (item, cents) in [("pear", 120), ("apple", 80), ("melon", 450), ("fig", 210)] {
        prices.insert(item, cents);
    }
    prices.insert("apple", 95);
    prices.remove(&"fig");

    println!("{} items in the price list", prices.len());
    for (item, cents) in prices.iter() {
        println!("{item:>6}: {cents} cents");
    }
    let cheapest = prices.iter().min_by_key(|(_, cents)| **cents);
    if let Some((item, _)) = cheapest {
        println!("cheapest: {item}");
    }
}
