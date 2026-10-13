use algoforge::searching::fibonacci_search::fibonacci_search;

fn main() {
    let prices = [3, 8, 13, 21, 34, 55, 89];
    for p in [21, 22, 89] {
        match fibonacci_search(&prices, &p) {
            Some(i) => println!("price {p} found at slot {i}"),
            None => println!("price {p} not listed"),
        }
    }
}
