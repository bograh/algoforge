use algoforge::dp::knapsack_01::{knapsack_01, knapsack_01_selection};

fn main() {
    // (weight, value) pairs for a small camping trip.
    let items = [(2, 3), (3, 4), (4, 5), (5, 8), (9, 10)];
    let capacity = 9;

    println!("items: {items:?}");
    println!("capacity: {capacity}");
    println!("best value: {}", knapsack_01(&items, capacity));

    let (value, chosen) = knapsack_01_selection(&items, capacity);
    println!("take items {chosen:?} for value {value}");
}
