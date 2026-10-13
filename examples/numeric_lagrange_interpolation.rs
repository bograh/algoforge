use algoforge::numeric::lagrange_interpolation::{lagrange_interpolate, Lagrange};

fn main() {
    // Samples of y = x^2 at three nodes recover the parabola between them.
    let xs = [0.0, 1.0, 2.0];
    let ys = [0.0, 1.0, 4.0];
    println!("one-shot at 1.5: {:?}", lagrange_interpolate(&xs, &ys, 1.5));

    // Build the barycentric form once and evaluate it on a grid.
    let poly =
        Lagrange::new(&[0.0, 1.0, 2.5, 4.0], &[1.0, -2.0, 0.5, 3.0]).expect("distinct nodes");
    for i in 0..=4 {
        let x = f64::from(i);
        println!("p({x}) = {:.4}", poly.eval(x));
    }

    println!(
        "repeated node: {:?}",
        lagrange_interpolate(&[1.0, 1.0], &[2.0, 3.0], 0.0)
    );
}
