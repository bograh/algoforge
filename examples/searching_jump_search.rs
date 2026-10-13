use algoforge::searching::jump_search::jump_search;

fn main() {
    let serials: Vec<u32> = (1..=100).map(|i| i * i).collect();
    for target in [49, 50, 10_000] {
        match jump_search(&serials, &target) {
            Some(i) => println!("{target} is square number {}", i + 1),
            None => println!("{target} is not in the list"),
        }
    }
}
