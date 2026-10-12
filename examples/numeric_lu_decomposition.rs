use algoforge::numeric::lu_decomposition::lu_decompose;

fn main() {
    let a = vec![
        vec![2.0, 1.0, 1.0],
        vec![4.0, -6.0, 0.0],
        vec![-2.0, 7.0, 2.0],
    ];
    let lu = lu_decompose(&a).expect("matrix is non-singular");
    println!("permutation: {:?}", lu.permutation());
    println!("L: {:?}", lu.lower());
    println!("U: {:?}", lu.upper());

    // One factorisation serves several right-hand sides.
    for b in [[5.0, -2.0, 9.0], [1.0, 0.0, 0.0]] {
        println!("solve A x = {b:?}: {:?}", lu.solve(&b));
    }

    let singular = vec![vec![1.0, 2.0], vec![2.0, 4.0]];
    println!("singular matrix: {:?}", lu_decompose(&singular));
}
