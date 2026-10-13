//! Fast Fourier transform.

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
    pub const fn new(_re: f64, _im: f64) -> Self {
        todo!()
    }
}

impl Add for Complex {
    type Output = Complex;

    fn add(self, _rhs: Complex) -> Complex {
        todo!()
    }
}

impl Sub for Complex {
    type Output = Complex;

    fn sub(self, _rhs: Complex) -> Complex {
        todo!()
    }
}

impl Mul for Complex {
    type Output = Complex;

    fn mul(self, _rhs: Complex) -> Complex {
        todo!()
    }
}

/// Computes the forward discrete Fourier transform of `input`.
///
/// Returns `None` if the length is zero or not a power of two.
pub fn fft(_input: &[Complex]) -> Option<Vec<Complex>> {
    todo!()
}

/// Computes the inverse transform, scaled so that `ifft(fft(x))` recovers `x`.
///
/// Returns `None` if the length is zero or not a power of two.
pub fn ifft(_input: &[Complex]) -> Option<Vec<Complex>> {
    todo!()
}
