//! Kahan compensated summation.
//!
//! Adding many floats to a running total loses low-order bits each time the total
//! is large. Kahan summation keeps a separate compensation term that records the
//! lost part and feeds it into the next addition. This version uses Neumaier's
//! rule, which compares magnitudes so that a term larger than the running total
//! is also compensated correctly.
//!
//! - Time: O(n) for n values
//! - Space: O(1), two `f64` values for the running state
//! - Error: roughly independent of n, versus O(n * epsilon) for naive summation

/// A running sum that carries a compensation term for the low-order bits lost on each add.
///
/// This is Neumaier's variant of Kahan summation, which also handles an added term that is
/// larger than the running total.
#[derive(Debug, Clone, Default)]
pub struct KahanSum {
    sum: f64,
    compensation: f64,
}

impl KahanSum {
    /// Creates an empty sum.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `value` to the running total.
    pub fn push(&mut self, value: f64) {
        let t = self.sum + value;
        // Whichever operand is smaller lost its low bits; recover them from the difference.
        if self.sum.abs() >= value.abs() {
            self.compensation += (self.sum - t) + value;
        } else {
            self.compensation += (value - t) + self.sum;
        }
        self.sum = t;
    }

    /// Returns the current total, including the accumulated compensation.
    pub fn value(&self) -> f64 {
        self.sum + self.compensation
    }
}

/// Sums `values` with Kahan compensation. Returns `0.0` for an empty slice.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::kahan_summation::sum;
///
/// assert_eq!(sum(&[1.0, 1e100, 1.0, -1e100]), 2.0);
/// ```
pub fn sum(values: &[f64]) -> f64 {
    let mut acc = KahanSum::new();
    for &v in values {
        acc.push(v);
    }
    acc.value()
}

/// Returns the compensated arithmetic mean, or `None` for an empty slice.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::kahan_summation::mean;
///
/// assert_eq!(mean(&[1.0, 2.0, 3.0, 4.0]), Some(2.5));
/// ```
pub fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    Some(sum(values) / values.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn empty_input() {
        assert_eq!(sum(&[]), 0.0);
        assert_eq!(mean(&[]), None);
    }

    #[test]
    fn exact_small_sums() {
        assert!(close(sum(&[1.0, 2.0, 3.0]), 6.0));
        assert!(close(mean(&[1.0, 2.0, 3.0, 4.0]).unwrap(), 2.5));
    }

    #[test]
    fn many_tenths_stay_close_to_exact() {
        // Plain left-to-right summation drifts visibly over a million additions.
        let values = vec![0.1; 1_000_000];
        assert!(close(sum(&values), 100_000.0));
    }

    #[test]
    fn keeps_small_terms_next_to_huge_ones() {
        // Classic Kahan returns 0 here; the compensated total is exactly 2.
        assert_eq!(sum(&[1.0, 1e100, 1.0, -1e100]), 2.0);
    }

    #[test]
    fn running_sum_matches_slice_sum() {
        let values = [0.25, -1.5, 3.75, 1e-3];
        let mut acc = KahanSum::new();
        for &v in &values {
            acc.push(v);
        }
        assert!(close(acc.value(), sum(&values)));
    }
}
