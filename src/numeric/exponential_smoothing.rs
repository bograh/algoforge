//! Simple exponential smoothing of a series.
//!
//! Simple exponential smoothing keeps one running estimate `s` and blends each new
//! observation into it: `s_t = alpha * x_t + (1 - alpha) * s_{t-1}`. A large
//! `alpha` tracks recent changes closely, while a small one averages over a long
//! history. Unlike a moving average, the weight of an observation decays
//! geometrically with its age, and no window length has to be chosen.
//!
//! The first output equals the first input, which seeds the recurrence. The
//! smoother only needs the previous estimate, so [`ExponentialSmoother`] handles
//! streaming data in constant space.
//!
//! - Time: O(n) for a series of length `n`
//! - Space: O(n) for [`exponential_smoothing`], O(1) for [`ExponentialSmoother`]

/// Smooths `data` with factor `alpha`, returning one smoothed value per input.
///
/// Returns `None` if `data` is empty or `alpha` is not in `(0, 1]`.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::exponential_smoothing::exponential_smoothing;
///
/// // s0 = 10, s1 = 0.5 * 20 + 0.5 * 10 = 15, s2 = 0.5 * 10 + 0.5 * 15 = 12.5.
/// let smoothed = exponential_smoothing(&[10.0, 20.0, 10.0], 0.5).unwrap();
/// assert_eq!(smoothed, vec![10.0, 15.0, 12.5]);
/// assert_eq!(exponential_smoothing(&[], 0.5), None);
/// ```
pub fn exponential_smoothing(data: &[f64], alpha: f64) -> Option<Vec<f64>> {
    if data.is_empty() {
        return None;
    }
    let mut smoother = ExponentialSmoother::new(alpha)?;
    data.iter().map(|&x| smoother.update(x)).collect()
}

/// A streaming exponential smoother that accepts one value at a time.
///
/// The first value seeds the state and is returned unchanged. Each later value
/// `x` produces `alpha * x + (1 - alpha) * previous`.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::exponential_smoothing::ExponentialSmoother;
///
/// let mut smoother = ExponentialSmoother::new(0.5).unwrap();
/// assert_eq!(smoother.update(10.0), Some(10.0));
/// assert_eq!(smoother.update(20.0), Some(15.0));
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ExponentialSmoother {
    alpha: f64,
    state: Option<f64>,
}

impl ExponentialSmoother {
    /// Creates a smoother with factor `alpha`. Returns `None` if `alpha` is not in
    /// `(0, 1]` (NaN is rejected too).
    pub fn new(alpha: f64) -> Option<Self> {
        if alpha > 0.0 && alpha <= 1.0 {
            Some(Self { alpha, state: None })
        } else {
            None
        }
    }

    /// Feeds the next observation and returns the smoothed value.
    pub fn update(&mut self, x: f64) -> Option<f64> {
        let next = match self.state {
            None => x,
            Some(prev) => self.alpha * x + (1.0 - self.alpha) * prev,
        };
        self.state = Some(next);
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: &[f64], expected: &[f64]) {
        assert_eq!(actual.len(), expected.len());
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 1e-12, "{a} != {e}");
        }
    }

    #[test]
    fn empty_input_gives_none() {
        assert_eq!(exponential_smoothing(&[], 0.5), None);
    }

    #[test]
    fn alpha_out_of_range_gives_none() {
        assert_eq!(exponential_smoothing(&[1.0], 0.0), None);
        assert_eq!(exponential_smoothing(&[1.0], -0.1), None);
        assert_eq!(exponential_smoothing(&[1.0], 1.5), None);
        assert_eq!(exponential_smoothing(&[1.0], f64::NAN), None);
    }

    #[test]
    fn alpha_one_is_the_series_itself() {
        let data = [3.0, 7.0, -2.0];
        assert_close(&exponential_smoothing(&data, 1.0).unwrap(), &data);
    }

    #[test]
    fn first_value_is_passed_through() {
        let out = exponential_smoothing(&[5.0, 1.0, 1.0], 0.5).unwrap();
        assert_eq!(out[0], 5.0);
    }

    #[test]
    fn hand_computed_recurrence() {
        // s0 = 10; s1 = 0.5 * 20 + 0.5 * 10 = 15; s2 = 0.5 * 10 + 0.5 * 15 = 12.5.
        let out = exponential_smoothing(&[10.0, 20.0, 10.0], 0.5).unwrap();
        assert_close(&out, &[10.0, 15.0, 12.5]);
    }

    #[test]
    fn constant_series_stays_constant() {
        let out = exponential_smoothing(&[4.0; 6], 0.3).unwrap();
        assert_close(&out, &[4.0; 6]);
    }

    #[test]
    fn streaming_matches_batch() {
        let data = [2.0, 9.0, 4.0, 4.5, 8.0];
        let batch = exponential_smoothing(&data, 0.4).unwrap();
        let mut smoother = ExponentialSmoother::new(0.4).unwrap();
        let streamed: Vec<f64> = data.iter().map(|&x| smoother.update(x).unwrap()).collect();
        assert_close(&streamed, &batch);
    }

    #[test]
    fn smoother_rejects_bad_alpha() {
        assert!(ExponentialSmoother::new(0.0).is_none());
        assert!(ExponentialSmoother::new(2.0).is_none());
    }
}
