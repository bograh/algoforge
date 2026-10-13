use algoforge::sorting::bitonic_sort::{bitonic_sort, bitonic_sort_by_key};

fn main() {
    let mut lanes = vec![31, 8, 77, 15, 2, 64];
    println!("before: {lanes:?}");
    bitonic_sort(&mut lanes);
    println!("after:  {lanes:?}");

    let mut names = vec!["Grace", "Al", "Barbara"];
    bitonic_sort_by_key(&mut names, |s| s.len());
    println!("by length: {names:?}");
}
