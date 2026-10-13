use algoforge::dp::house_robber::{max_loot, max_loot_circular};

fn main() {
    let street = [2, 7, 9, 3, 1];
    println!("line of houses: {}", max_loot(&street));

    let ring = [2, 3, 2];
    println!("ring of houses: {}", max_loot_circular(&ring));
    println!("ring with one house: {}", max_loot_circular(&[7]));
}
