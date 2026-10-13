use algoforge::searching::kth_smallest_two_sorted::{kth_smallest_two_sorted, median_two_sorted};

fn main() {
    let shard_a = [3, 8, 15, 22];
    let shard_b = [1, 9, 10];
    println!(
        "rank 4 (0-based): {:?}",
        kth_smallest_two_sorted(&shard_a, &shard_b, 4)
    );
    println!("median: {:?}", median_two_sorted(&shard_a, &shard_b));
}
