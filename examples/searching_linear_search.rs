use algoforge::searching::linear_search::{linear_search, linear_search_by};

fn main() {
    let inventory = ["bolt", "nut", "washer", "gear"];
    match linear_search(&inventory, &"washer") {
        Some(i) => println!("washer is in slot {i}"),
        None => println!("washer not found"),
    }

    let readings = [4, 17, 9, 23];
    let first_large = linear_search_by(&readings, |&r| r > 20);
    println!("first reading above 20 is at index {first_large:?}");
}
