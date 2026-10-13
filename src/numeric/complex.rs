//! Complex numbers.

use std::ops::{Add, Mul, Neg, Sub};

/// A complex number `re + im * i`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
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

    /// Returns the complex conjugate `re - im * i`.
    pub fn conj(self) -> Self {
        todo!()
    }

    /// Returns the magnitude `|z|`.
    pub fn abs(self) -> f64 {
        todo!()
    }

    /// Returns the argument (angle from the positive real axis) in `(-pi, pi]`.
    pub fn arg(self) -> f64 {
        todo!()
    }

    /// Builds `r * e^(i * theta)` from a magnitude and an angle.
    pub fn from_polar(_r: f64, _theta: f64) -> Self {
        todo!()
    }

    /// Returns `e^z`.
    pub fn exp(self) -> Self {
        todo!()
    }

    /// Divides by `rhs`, or returns `None` when `rhs` is (near) zero.
    pub fn checked_div(self, _rhs: Self) -> Option<Self> {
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

impl Neg for Complex {
    type Output = Complex;

    fn neg(self) -> Complex {
        todo!()
    }
}
