use algoforge::numeric::fft::{fft, Complex};
use std::f64::consts::PI;

fn main() {
    // A signal made of a 1-cycle and a 3-cycle sine wave over 16 samples.
    let n = 16;
    let samples: Vec<Complex> = (0..n)
        .map(|k| {
            let t = 2.0 * PI * k as f64 / n as f64;
            Complex::new(t.sin() + 0.5 * (3.0 * t).sin(), 0.0)
        })
        .collect();
    let spectrum = fft(&samples).expect("length is a power of two");
    for (bin, z) in spectrum.iter().enumerate().take(n / 2) {
        let magnitude = (z.re * z.re + z.im * z.im).sqrt();
        if magnitude > 1e-6 {
            println!("bin {bin}: magnitude {magnitude:.3}");
        }
    }
    println!("length 12 gives {:?}", fft(&samples[..12]).is_none());
}
