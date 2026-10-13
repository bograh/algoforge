use algoforge::numeric::horner::{horner, horner_with_derivative};

fn main() {
    // p(x) = 1 + 2x + 3x^2
    let coeffs = [1.0, 2.0, 3.0];
    for x in [0.0, 1.0, 2.0] {
        println!("p({x}) = {:?}", horner(&coeffs, x));
    }

    // q(x) = x^3 - x, with its derivative, at x = -2.
    let (value, slope) = horner_with_derivative(&[0.0, -1.0, 0.0, 1.0], -2.0).expect("non-empty");
    println!("q(-2) = {value}, q'(-2) = {slope}");

    println!("empty polynomial: {:?}", horner(&[], 1.0));
}
