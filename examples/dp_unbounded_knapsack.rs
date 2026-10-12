use algoforge::dp::unbounded_knapsack::{unbounded_knapsack, unbounded_knapsack_counts};

fn main() {
    // (weight, value) for cut-to-length boards: a 2m piece, a 3m piece and a 5m piece.
    let pieces = [(2, 3), (3, 4), (5, 7)];
    let length = 11;

    println!("pieces: {pieces:?}");
    println!("length: {length}");
    println!("best value: {}", unbounded_knapsack(&pieces, length));

    let (value, counts) = unbounded_knapsack_counts(&pieces, length);
    println!("cut counts per piece {counts:?} give value {value}");
}
