use algoforge::geometry::manhattan_chebyshev::{chebyshev, manhattan};

fn main() {
    let a = [0, 0];
    let b = [3, 4];
    println!("grid steps from {a:?} to {b:?}: {:?}", manhattan(&a, &b));
    println!("king moves from {a:?} to {b:?}: {:?}", chebyshev(&a, &b));

    let p = [1, 2, 3];
    let q = [4, 0, 3];
    println!("3-D Manhattan: {:?}", manhattan(&p, &q));
    println!("3-D Chebyshev: {:?}", chebyshev(&p, &q));
    println!("mismatched dimensions: {:?}", manhattan(&[1, 2], &[1]));
}
