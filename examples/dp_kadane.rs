use algoforge::dp::kadane::max_subarray_sum;

fn main() {
    let daily_change = [-2, 1, -3, 4, -1, 2, 1, -5, 4];
    match max_subarray_sum(&daily_change) {
        Some(best) => println!("best run of gains: {best}"),
        None => println!("no values"),
    }

    let losses = [-5, -2, -8];
    println!(
        "least bad run among losses: {:?}",
        max_subarray_sum(&losses)
    );
    println!("empty input: {:?}", max_subarray_sum(&[]));
}
