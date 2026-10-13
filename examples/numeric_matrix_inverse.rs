use algoforge::numeric::matrix_inverse::{inverse, max_residual};

fn main() {
    let a = vec![vec![4.0, 7.0], vec![2.0, 6.0]];
    match inverse(&a) {
        Some(inv) => {
            println!("A^-1 = {inv:?}");
            if let Some(r) = max_residual(&a, &inv) {
                println!("max |A * A^-1 - I| = {r:.2e}");
            }
        }
        None => println!("A is singular"),
    }

    let singular = vec![vec![1.0, 2.0], vec![2.0, 4.0]];
    println!("singular matrix inverse: {:?}", inverse(&singular));
}
