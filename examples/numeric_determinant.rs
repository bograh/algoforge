use algoforge::numeric::determinant::{determinant, determinant_exact};

fn main() {
    let a = vec![
        vec![6.0, 1.0, 1.0],
        vec![4.0, -2.0, 5.0],
        vec![2.0, 8.0, 7.0],
    ];
    println!("float determinant: {:?}", determinant(&a));

    let exact = vec![vec![6, 1, 1], vec![4, -2, 5], vec![2, 8, 7]];
    println!("exact determinant: {:?}", determinant_exact(&exact));

    let singular = vec![vec![1.0, 2.0], vec![2.0, 4.0]];
    println!("singular matrix:   {:?}", determinant(&singular));

    println!("non-square:        {:?}", determinant(&[vec![1.0, 2.0]]));
}
