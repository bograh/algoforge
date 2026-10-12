use algoforge::dp::longest_increasing_subsequence::{lis_length, longest_increasing_subsequence};

fn main() {
    let heights = [10, 9, 2, 5, 3, 7, 101, 18];
    println!("heights: {heights:?}");
    println!("length: {}", lis_length(&heights));
    println!("one LIS: {:?}", longest_increasing_subsequence(&heights));

    let words = ["pear", "apple", "fig", "banana", "cherry"];
    println!(
        "alphabetical run: {:?}",
        longest_increasing_subsequence(&words)
    );
}
