use algoforge::numeric::power_iteration::dominant_eigen;

fn main() {
    // A small symmetric matrix, such as a covariance matrix.
    let m = vec![
        vec![4.0, 1.0, 0.0],
        vec![1.0, 3.0, 1.0],
        vec![0.0, 1.0, 2.0],
    ];
    match dominant_eigen(&m, 10_000, 1e-12) {
        Some((lambda, v)) => {
            println!("dominant eigenvalue: {lambda:.6}");
            println!(
                "eigenvector: {:?}",
                v.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>()
            );
        }
        None => println!("did not converge"),
    }
}
