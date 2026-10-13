use algoforge::sorting::pancake_sort::{pancake_sort, pancake_sort_count_flips};

fn main() {
    let mut stack = vec![7, 2, 9, 4, 1, 8];
    println!("before: {stack:?}");
    pancake_sort(&mut stack);
    println!("after:  {stack:?}");

    let mut hand = vec![5, 4, 3, 2, 1];
    let flips = pancake_sort_count_flips(&mut hand);
    println!("reversed hand sorted with {flips} flips: {hand:?}");
}
