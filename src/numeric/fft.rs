//! Fast Fourier transform.
//!
//! The discrete Fourier transform maps `n` samples to `n` frequency bins. The radix-2
//! Cooley-Tukey algorithm splits each transform into two half-size transforms over
//! even and odd indices, then combines them with butterflies. The input is first
//! reordered by bit reversal so the butterflies can run in place, stage by stage.
//! The inverse transform reuses the forward code with the opposite sign, then
//! divides by `n`.
//!
//! - Time: O(n log n) for a power-of-two length n
//! - Space: O(n) for the output copy
//! - Lengths that are not a power of two return `None`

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
///
/// # Examples
///
/// ```
/// use algoforge::numeric::fft::{fft, Complex};
///
/// let x = [Complex::new(1.0, 0.0); 4];
/// let spectrum = fft(&x).unwrap();
/// assert!((spectrum[0].re - 4.0).abs() < 1e-12);
/// assert!(spectrum[1].re.abs() < 1e-12);
/// ```
pub fn fft(input: &[Complex]) -> Option<Vec<Complex>> {
    transform(input, -1.0)
}

/// Computes the inverse transform, scaled so that `ifft(fft(x))` recovers `x`.
///
/// Returns `None` if the length is zero or not a power of two.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::fft::{fft, ifft, Complex};
///
/// let x = [Complex::new(1.0, 0.0), Complex::new(2.0, 0.0)];
/// let back = ifft(&fft(&x).unwrap()).unwrap();
/// assert!((back[1].re - 2.0).abs() < 1e-12);
/// ```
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
        // Each factor is computed directly rather than by repeated multiplication,
        // so rounding error does not build up across a stage.
        let twiddles: Vec<Complex> = (0..len / 2)
            .map(|k| Complex::from_angle(sign * 2.0 * PI * k as f64 / len as f64))
            .collect();
        for start in (0..n).step_by(len) {
            for (k, &w) in twiddles.iter().enumerate() {
                let even = data[start + k];
                let odd = w * data[start + k + len / 2];
                data[start + k] = even + odd;
                data[start + k + len / 2] = even - odd;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Complex, b: Complex) -> bool {
        (a.re - b.re).abs() < 1e-9 && (a.im - b.im).abs() < 1e-9
    }

    fn real(values: &[f64]) -> Vec<Complex> {
        values.iter().map(|&x| Complex::new(x, 0.0)).collect()
    }

    #[test]
    fn rejects_empty_and_non_power_of_two_lengths() {
        assert_eq!(fft(&[]), None);
        assert_eq!(fft(&real(&[1.0, 2.0, 3.0])), None);
        assert_eq!(ifft(&real(&[1.0; 6])), None);
    }

    #[test]
    fn single_sample_is_unchanged() {
        let z = Complex::new(2.0, -3.0);
        assert_eq!(fft(&[z]), Some(vec![z]));
    }

    #[test]
    fn impulse_has_flat_spectrum() {
        let spectrum = fft(&real(&[1.0, 0.0, 0.0, 0.0])).unwrap();
        assert!(spectrum.iter().all(|&z| close(z, Complex::new(1.0, 0.0))));
    }

    #[test]
    fn constant_signal_has_only_dc_term() {
        let spectrum = fft(&real(&[1.0; 4])).unwrap();
        assert!(close(spectrum[0], Complex::new(4.0, 0.0)));
        assert!(spectrum[1..]
            .iter()
            .all(|&z| close(z, Complex::new(0.0, 0.0))));
    }

    #[test]
    fn cosine_concentrates_in_two_bins() {
        let n = 8;
        let samples: Vec<f64> = (0..n)
            .map(|k| (2.0 * PI * k as f64 / n as f64).cos())
            .collect();
        let spectrum = fft(&real(&samples)).unwrap();
        assert!(close(spectrum[1], Complex::new(4.0, 0.0)));
        assert!(close(spectrum[7], Complex::new(4.0, 0.0)));
        for (k, &z) in spectrum.iter().enumerate() {
            if k != 1 && k != 7 {
                assert!(close(z, Complex::new(0.0, 0.0)), "bin {k}");
            }
        }
    }

    #[test]
    fn long_round_trip_is_accurate() {
        let mut x: u64 = 99;
        let input: Vec<Complex> = (0..64)
            .map(|_| {
                x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                Complex::new((x >> 40) as f64 / 1e6, 0.0)
            })
            .collect();
        let back = ifft(&fft(&input).unwrap()).unwrap();
        assert!(input.iter().zip(&back).all(|(&a, &b)| close(a, b)));
    }

    #[test]
    fn inverse_recovers_the_input() {
        let x = real(&[1.0, 2.0, 3.0, 4.0, 0.0, -1.0, 2.0, 5.0]);
        let back = ifft(&fft(&x).unwrap()).unwrap();
        assert!(x.iter().zip(&back).all(|(&a, &b)| close(a, b)));
    }
}
