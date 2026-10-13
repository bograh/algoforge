//! Complex numbers.
//!
//! A complex number is a pair `re + im * i` with `i * i = -1`. The type implements
//! addition, subtraction, multiplication and negation, plus polar helpers. Division
//! returns `None` when the divisor is zero, instead of producing infinities.
//!
//! - Time: O(1) for every operation (`exp`, `arg` and `from_polar` call libm)
//! - Space: O(1), the type is two `f64` values

use std::ops::{Add, Mul, Neg, Sub};

/// Denominators with squared magnitude below this are treated as zero.
const EPSILON: f64 = 1e-300;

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
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::numeric::complex::Complex;
    ///
    /// let z = Complex::new(1.0, 2.0) * Complex::new(3.0, -1.0);
    /// assert_eq!(z, Complex::new(5.0, 5.0));
    /// ```
    pub const fn new(re: f64, im: f64) -> Self {
        Complex { re, im }
    }

    /// Returns the complex conjugate `re - im * i`.
    pub fn conj(self) -> Self {
        Complex::new(self.re, -self.im)
    }

    /// Returns the magnitude `|z|`.
    pub fn abs(self) -> f64 {
        // hypot avoids overflow when the squares of the parts would not fit in an f64.
        self.re.hypot(self.im)
    }

    /// Returns the argument (angle from the positive real axis) in `(-pi, pi]`.
    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }

    /// Builds `r * e^(i * theta)` from a magnitude and an angle.
    pub fn from_polar(r: f64, theta: f64) -> Self {
        Complex::new(r * theta.cos(), r * theta.sin())
    }

    /// Returns `e^z`.
    pub fn exp(self) -> Self {
        Complex::from_polar(self.re.exp(), self.im)
    }

    /// Divides by `rhs`, or returns `None` when `rhs` is (near) zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::numeric::complex::Complex;
    ///
    /// let q = Complex::new(5.0, 5.0).checked_div(Complex::new(1.0, 2.0));
    /// assert_eq!(q, Some(Complex::new(3.0, -1.0)));
    /// assert_eq!(Complex::new(1.0, 0.0).checked_div(Complex::new(0.0, 0.0)), None);
    /// ```
    pub fn checked_div(self, rhs: Self) -> Option<Self> {
        let denom = rhs.re * rhs.re + rhs.im * rhs.im;
        if denom < EPSILON {
            return None;
        }
        // (a + bi) / (c + di) = ((ac + bd) + (bc - ad)i) / (c^2 + d^2)
        let re = (self.re * rhs.re + self.im * rhs.im) / denom;
        let im = (self.im * rhs.re - self.re * rhs.im) / denom;
        Some(Complex::new(re, im))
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

impl Neg for Complex {
    type Output = Complex;

    fn neg(self) -> Complex {
        Complex::new(-self.re, -self.im)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn close(a: Complex, b: Complex) -> bool {
        (a.re - b.re).abs() < 1e-9 && (a.im - b.im).abs() < 1e-9
    }

    #[test]
    fn multiplies_and_subtracts() {
        let product = Complex::new(1.0, 2.0) * Complex::new(3.0, -1.0);
        assert!(close(product, Complex::new(5.0, 5.0)));
        assert!(close(
            Complex::new(5.0, 5.0) - Complex::new(1.0, 2.0),
            Complex::new(4.0, 3.0)
        ));
        assert!(close(-Complex::new(1.0, -2.0), Complex::new(-1.0, 2.0)));
    }

    #[test]
    fn divides_by_inverse_of_product() {
        let q = Complex::new(5.0, 5.0).checked_div(Complex::new(1.0, 2.0));
        assert!(close(q.unwrap(), Complex::new(3.0, -1.0)));
        assert_eq!(
            Complex::new(1.0, 1.0).checked_div(Complex::new(0.0, 0.0)),
            None
        );
    }

    #[test]
    fn magnitude_argument_and_conjugate() {
        let z = Complex::new(3.0, 4.0);
        assert!((z.abs() - 5.0).abs() < 1e-9);
        assert!(close(z.conj(), Complex::new(3.0, -4.0)));
        assert!((Complex::new(0.0, 1.0).arg() - PI / 2.0).abs() < 1e-9);
    }

    #[test]
    fn magnitude_does_not_overflow_for_large_parts() {
        let z = Complex::new(3e200, 4e200);
        let expected = 5e200;
        assert!((z.abs() - expected).abs() <= 1e-9 * expected);
    }

    #[test]
    fn exp_of_i_pi_is_minus_one() {
        let e = Complex::new(0.0, PI).exp();
        assert!(close(e, Complex::new(-1.0, 0.0)));
        assert!(close(Complex::from_polar(2.0, 0.0), Complex::new(2.0, 0.0)));
    }
}
