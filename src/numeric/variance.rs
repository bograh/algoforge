//! Variance of a sample of real numbers.
//!
//! The variance measures how far values spread around their mean. This module
//! computes the population variance (divisor `n`) with [`variance`] and the
//! unbiased sample variance (divisor `n - 1`) with [`sample_variance`].
//!
//! The implementation uses Welford's single-pass update. Each value nudges a
//! running mean and a running sum of squared deviations, which avoids the
//! catastrophic cancellation of the textbook `E[x^2] - E[x]^2` formula.
//!
//! - Time: O(n)
//! - Space: O(1)

/// Returns the population variance of `data`, or `None` if `data` is empty.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::variance::variance;
///
/// assert_eq!(variance(&[1.0, 2.0, 3.0, 4.0]), Some(1.25));
/// assert_eq!(variance(&[]), None);
/// ```
pub fn variance(data: &[f64]) -> Option<f64> {
    let (count, _mean, m2) = welford(data)?;
    Some(m2 / count as f64)
}

/// Returns the unbiased sample variance (divisor `n - 1`), or `None` when
/// fewer than two values are given.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::variance::sample_variance;
///
/// let v = sample_variance(&[1.0, 2.0, 3.0, 4.0]).unwrap();
/// assert!((v - 5.0 / 3.0).abs() < 1e-12);
/// assert_eq!(sample_variance(&[7.0]), None);
/// ```
pub fn sample_variance(data: &[f64]) -> Option<f64> {
    let (count, _mean, m2) = welford(data)?;
    if count < 2 {
        None
    } else {
        Some(m2 / (count - 1) as f64)
    }
}

/// Single-pass Welford update. Returns `(count, mean, sum of squared deviations)`.
fn welford(data: &[f64]) -> Option<(usize, f64, f64)> {
    if data.is_empty() {
        return None;
    }
    let mut count = 0usize;
    let mut mean = 0.0;
    let mut m2 = 0.0;
    for &x in data {
        count += 1;
        let delta = x - mean;
        mean += delta / count as f64;
        m2 += delta * (x - mean);
    }
    Some((count, mean, m2))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-12;

    #[test]
    fn empty_input_has_no_variance() {
        assert_eq!(variance(&[]), None);
        assert_eq!(sample_variance(&[]), None);
    }

    #[test]
    fn single_value_has_zero_variance() {
        assert_eq!(variance(&[42.0]), Some(0.0));
        assert_eq!(sample_variance(&[42.0]), None);
    }

    #[test]
    fn constant_data_has_zero_variance() {
        assert_eq!(variance(&[3.5, 3.5, 3.5]), Some(0.0));
    }

    #[test]
    fn textbook_example() {
        let data = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
        let v = variance(&data).unwrap();
        assert!((v - 4.0).abs() < EPS);
    }

    #[test]
    fn is_invariant_under_shift() {
        let base = variance(&[1.0, 2.0, 3.0, 4.0]).unwrap();
        let shifted = variance(&[101.0, 102.0, 103.0, 104.0]).unwrap();
        assert!((base - shifted).abs() < EPS);
    }

    #[test]
    fn stable_for_large_offset() {
        // A naive sum-of-squares formula loses all precision here.
        let data = [1e9 + 4.0, 1e9 + 7.0, 1e9 + 13.0, 1e9 + 16.0];
        let v = variance(&data).unwrap();
        assert!((v - 22.5).abs() < 1e-6);
    }

    #[test]
    fn sample_variance_uses_n_minus_one() {
        let v = sample_variance(&[1.0, 2.0, 3.0, 4.0]).unwrap();
        assert!((v - 5.0 / 3.0).abs() < EPS);
    }
}
