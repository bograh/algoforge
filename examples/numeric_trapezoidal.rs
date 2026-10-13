use algoforge::numeric::trapezoidal::{trapezoidal, trapezoidal_to_tolerance};

fn main() {
    let half_sine = trapezoidal(f64::sin, 0.0, std::f64::consts::PI, 1000);
    println!("integral of sin on [0, pi] with 1000 trapezoids: {half_sine:?}");

    let square = trapezoidal_to_tolerance(|x| x * x, 0.0, 1.0, 1e-9, 30);
    println!("integral of x^2 on [0, 1] to 1e-9: {square:?}");

    let none = trapezoidal(|x| x, 0.0, 1.0, 0);
    println!("zero trapezoids: {none:?}");
}
