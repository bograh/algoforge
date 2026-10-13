use algoforge::numeric::secant::secant;

fn main() {
    let sqrt2 = secant(|x| x * x - 2.0, 1.0, 2.0, 1e-12, 100);
    println!("root of x^2 - 2 from (1, 2): {sqrt2:?}");

    let dottie = secant(|x| x.cos() - x, 0.0, 1.0, 1e-12, 100);
    println!("root of cos(x) - x from (0, 1): {dottie:?}");

    let flat = secant(|_| 1.0, 0.0, 1.0, 1e-12, 10);
    println!("constant function: {flat:?}");
}
