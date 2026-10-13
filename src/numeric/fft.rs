//! Fast Fourier transform.

use std::f64::consts::PI;
use std::ops::{Add, Mul, Sub};

/// A complex number used by the transform.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Complex {
    /// The real part.
    pub re: f64,
    /// The imaginary part.
    pub im: f64,
}

impl Complex {
    /// Creates a complex number from its real and imaginary parts.
    pub const fn new(re: f64, im: f64) -> Self {
        Complex { re, im }
    }

    /// Returns `e^(i * theta)` on the unit circle.
    fn from_angle(theta: f64) -> Self {
        Complex::new(theta.cos(), theta.sin())
    }
}

impl Add for Complex {
    type Output = Complex;

    fn add(self, rhs: Complex) -> Complex {
        Complex::new(self.re + rhs.re, self.im + rhs.im)
    }
}

impl Sub for Complex {
    type Output = Complex;

    fn sub(self, rhs: Complex) -> Complex {
        Complex::new(self.re - rhs.re, self.im - rhs.im)
    }
}

impl Mul for Complex {
    type Output = Complex;

    fn mul(self, rhs: Complex) -> Complex {
        Complex::new(
            self.re * rhs.re - self.im * rhs.im,
            self.re * rhs.im + self.im * rhs.re,
        )
    }
}

/// Computes the forward discrete Fourier transform of `input`.
///
/// Returns `None` if the length is zero or not a power of two.
pub fn fft(input: &[Complex]) -> Option<Vec<Complex>> {
    transform(input, -1.0)
}

/// Computes the inverse transform, scaled so that `ifft(fft(x))` recovers `x`.
///
/// Returns `None` if the length is zero or not a power of two.
pub fn ifft(input: &[Complex]) -> Option<Vec<Complex>> {
    let mut out = transform(input, 1.0)?;
    let scale = 1.0 / out.len() as f64;
    for z in &mut out {
        *z = Complex::new(z.re * scale, z.im * scale);
    }
    Some(out)
}

/// Iterative radix-2 Cooley-Tukey transform. `sign` is -1 for the forward transform.
fn transform(input: &[Complex], sign: f64) -> Option<Vec<Complex>> {
    let n = input.len();
    if n == 0 || !n.is_power_of_two() {
        return None;
    }
    let mut data = bit_reverse_copy(input);
    let mut len = 2;
    while len <= n {
        let step = Complex::from_angle(sign * 2.0 * PI / len as f64);
        for start in (0..n).step_by(len) {
            let mut twiddle = Complex::new(1.0, 0.0);
            for k in 0..len / 2 {
                let even = data[start + k];
                let odd = twiddle * data[start + k + len / 2];
                data[start + k] = even + odd;
                data[start + k + len / 2] = even - odd;
                twiddle = twiddle * step;
            }
        }
        len <<= 1;
    }
    Some(data)
}

/// Copies `input` into bit-reversed index order, the layout the in-place butterflies need.
fn bit_reverse_copy(input: &[Complex]) -> Vec<Complex> {
    let n = input.len();
    let bits = n.trailing_zeros();
    let mut out = vec![Complex::default(); n];
    for (i, &z) in input.iter().enumerate() {
        // For n = 1 the shift equals the word width, so checked_shr yields None.
        let j = i
            .reverse_bits()
            .checked_shr(usize::BITS - bits)
            .unwrap_or(0);
        out[j] = z;
    }
    out
}
