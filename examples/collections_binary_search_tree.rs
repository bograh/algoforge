use algoforge::collections::binary_search_tree::BinarySearchTree;

fn main() {
    let mut prices = BinarySearchTree::new();
    for (item, cents) in [("tea", 250), ("coffee", 320), ("water", 150), ("cake", 480)] {
        prices.insert(item, cents);
    }

    println!("menu in order:");
    for (item, cents) in prices.iter() {
        println!("  {item:<8} {cents:>4}");
    }

    if let Some(old) = prices.insert("tea", 275) {
        println!("tea price changed from {old} to 275");
    }
    println!("removed cake at {:?}", prices.remove(&"cake"));
    println!(
        "first item: {:?}, last item: {:?}",
        prices.min(),
        prices.max()
    );
}
