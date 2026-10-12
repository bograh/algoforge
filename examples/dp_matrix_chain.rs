use algoforge::dp::matrix_chain::{matrix_chain_min_cost, matrix_chain_parenthesization};

fn main() {
    // Matrices A1..A6 with dimensions 30x35, 35x15, 15x5, 5x10, 10x20, 20x25.
    let dims = [30, 35, 15, 5, 10, 20, 25];
    println!("dimensions: {dims:?}");
    println!("min multiplications: {}", matrix_chain_min_cost(&dims));

    let (cost, order) = matrix_chain_parenthesization(&dims);
    println!("best order costs {cost}: {order}");

    let (naive_cost, naive_order) = matrix_chain_parenthesization(&[10, 100, 5, 50]);
    println!("small chain: {naive_order} costs {naive_cost}");
}
