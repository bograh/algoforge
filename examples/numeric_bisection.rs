use algoforge::numeric::bisection::bisection;

fn main() {
    let sqrt2 = bisection(|x| x * x - 2.0, 0.0, 2.0, 1e-12, 200);
    println!("root of x^2 - 2 on [0, 2]: {sqrt2:?}");

    let cosine = bisection(f64::cos, 0.0, 3.0, 1e-12, 200);
    println!("root of cos(x) on [0, 3]:  {cosine:?}");

    let no_sign_change = bisection(|x| x * x + 1.0, -1.0, 1.0, 1e-12, 200);
    println!("x^2 + 1 on [-1, 1]:        {no_sign_change:?}");
}
