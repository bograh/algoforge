use algoforge::numeric::complex::Complex;

fn main() {
    let a = Complex::new(1.0, 2.0);
    let b = Complex::new(3.0, -1.0);
    println!("a * b = {:?}", a * b);
    println!("a / b = {:?}", a.checked_div(b));
    println!("|3 + 4i| = {}", Complex::new(3.0, 4.0).abs());
    println!("arg(i) = {:.4}", Complex::new(0.0, 1.0).arg());
    println!(
        "e^(i*pi) = {:?}",
        Complex::new(0.0, std::f64::consts::PI).exp()
    );
    println!(
        "1 / 0 = {:?}",
        Complex::new(1.0, 0.0).checked_div(Complex::new(0.0, 0.0))
    );
}
