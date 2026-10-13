use algoforge::bits::subset_enumeration::{submasks, subsets};

fn main() {
    let toppings = ["cheese", "ham", "olives"];
    for s in subsets(&toppings).unwrap_or_default() {
        println!("pizza with {s:?}");
    }
    let masks: Vec<u64> = submasks(0b1011).collect();
    println!("submasks of 1011: {masks:?}");
}
