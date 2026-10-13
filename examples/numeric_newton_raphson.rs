use algoforge::numeric::newton_raphson::{newton_raphson, newton_raphson_multistart};

fn main() {
    let sqrt2 = newton_raphson(|x| x * x - 2.0, |x| 2.0 * x, 1.0, 1e-12, 50);
    println!("root of x^2 - 2 near 1.0: {sqrt2:?}");

    let cbrt10 = newton_raphson(|x| x.powi(3) - 10.0, |x| 3.0 * x * x, 2.0, 1e-12, 50);
    println!("root of x^3 - 10 near 2.0: {cbrt10:?}");

    let flat = newton_raphson(|x| x * x + 1.0, |_| 0.0, 1.0, 1e-12, 10);
    println!("flat derivative: {flat:?}");

    let multi = newton_raphson_multistart(|x| x * x - 4.0, |x| 2.0 * x, &[0.0, 3.0], 1e-12, 50);
    println!("multistart root of x^2 - 4: {multi:?}");
}
