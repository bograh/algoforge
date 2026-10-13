use algoforge::numeric::simpson::{adaptive_simpson, simpson};

fn main() {
    let cubic = simpson(|x| x * x * x, 0.0, 2.0, 2);
    println!("integral of x^3 on [0, 2] with n = 2: {cubic:?}");

    let half_sine = simpson(f64::sin, 0.0, std::f64::consts::PI, 100);
    println!("integral of sin on [0, pi] with n = 100: {half_sine:?}");

    let peaked = adaptive_simpson(|x| 1.0 / (1.0 + x * x), 0.0, 1.0, 1e-10);
    println!("adaptive integral of 1 / (1 + x^2) on [0, 1]: {peaked:?}");

    let odd = simpson(|x| x, 0.0, 1.0, 3);
    println!("odd interval count: {odd:?}");
}
