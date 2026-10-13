use algoforge::dp::subset_sum::{subset_sum, subset_sum_indices};

fn main() {
    let coins = [3, 34, 4, 12, 5, 2];
    for target in [9, 26, 1] {
        println!(
            "target {target:>2}: reachable = {}",
            subset_sum(&coins, target)
        );
    }

    match subset_sum_indices(&coins, 9) {
        Some(indices) => {
            let picked: Vec<usize> = indices.iter().map(|&i| coins[i]).collect();
            println!("one subset for 9: {picked:?}");
        }
        None => println!("9 is not reachable"),
    }
}
