use algoforge::searching::exponential_search::exponential_search;

fn main() {
    let ids: Vec<u64> = (0..1_000_000).map(|i| i * 2).collect();
    for target in [0, 14, 999_998, 7] {
        match exponential_search(&ids, &target) {
            Some(i) => println!("id {target} found at index {i}"),
            None => println!("id {target} not present"),
        }
    }
}
