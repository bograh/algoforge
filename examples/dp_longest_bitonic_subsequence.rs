use algoforge::dp::longest_bitonic_subsequence::{longest_bitonic, longest_bitonic_len};

fn main() {
    let heights = [1, 11, 2, 10, 4, 5, 2, 1];
    println!("heights: {heights:?}");
    println!("longest bitonic length: {}", longest_bitonic_len(&heights));
    let picked: Vec<i32> = longest_bitonic(&heights).into_iter().copied().collect();
    println!("one such subsequence: {picked:?}");
}
