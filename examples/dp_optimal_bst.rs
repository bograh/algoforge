use algoforge::dp::optimal_bst::min_search_cost;

fn main() {
    let keys = ["apple", "bread", "cherry"];
    let freq = [34, 8, 50];
    for (key, f) in keys.iter().zip(freq) {
        println!("{key}: searched {f} times");
    }
    println!("minimum expected cost: {}", min_search_cost(&freq));
    println!("uniform 7 keys: {}", min_search_cost(&[1; 7]));
}
