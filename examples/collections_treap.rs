use algoforge::collections::treap::Treap;

fn main() {
    let mut inventory = Treap::with_seed(2024);
    for (sku, stock) in [(104, 12), (17, 3), (88, 40), (52, 0)] {
        inventory.insert(sku, stock);
    }
    println!("tree height: {}", inventory.height());
    println!("stock of sku 88: {:?}", inventory.get(&88));

    if let Some(old) = inventory.insert(17, 5) {
        println!("restocked sku 17 from {old} to 5");
    }
    println!("discontinued sku 52: {:?}", inventory.remove(&52));

    for (sku, stock) in inventory.iter() {
        println!("sku {sku:>3}: {stock:>3} in stock");
    }
}
