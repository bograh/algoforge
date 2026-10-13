//! Simple moving average of a series.
//!
//! A simple moving average (SMA) replaces each point with the mean of the last `w`
//! values, which smooths short-term noise while keeping the overall trend. The
//! output has `n - w + 1` values, one per full window, so no padding is invented.
//!
//! Averaging each window from scratch costs O(n w). The implementation keeps a
//! rolling sum instead: each new window adds the entering value and subtracts the
//! leaving one, giving O(n) overall with a single running total.
//!
//! - Time: O(n)
//! - Space: O(n) for the output

/// Returns the simple moving average of `data` over windows of length `window`.
///
/// The result has `data.len() - window + 1` values. Returns `None` if `window` is
/// zero or longer than `data`.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::moving_average::simple_moving_average;
///
/// let sma = simple_moving_average(&[1.0, 2.0, 3.0, 4.0, 5.0], 2).unwrap();
/// assert_eq!(sma, vec![1.5, 2.5, 3.5, 4.5]);
/// assert_eq!(simple_moving_average(&[1.0], 2), None);
/// ```
pub fn simple_moving_average(data: &[f64], window: usize) -> Option<Vec<f64>> {
    if window == 0 || window > data.len() {
        return None;
    }
    let w = window as f64;
    // Rolling sum: add the entering value and drop the leaving one.
    let mut sum: f64 = data[..window].iter().sum();
    let mut out = Vec::with_capacity(data.len() - window + 1);
    out.push(sum / w);
    for i in window..data.len() {
        sum += data[i] - data[i - window];
        out.push(sum / w);
    }
    Some(out)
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
    fn zero_or_oversized_window_gives_none() {
        assert_eq!(simple_moving_average(&[1.0, 2.0], 0), None);
        assert_eq!(simple_moving_average(&[1.0, 2.0], 3), None);
    }

    #[test]
    fn window_equal_to_length_gives_one_mean() {
        assert_close(&simple_moving_average(&[1.0, 2.0, 3.0], 3).unwrap(), &[2.0]);
    }

    #[test]
    fn window_of_one_is_the_series_itself() {
        let data = [4.0, -1.0, 2.5];
        assert_close(&simple_moving_average(&data, 1).unwrap(), &data);
    }

    #[test]
    fn averages_consecutive_windows() {
        let result = simple_moving_average(&[1.0, 2.0, 3.0, 4.0, 5.0], 2).unwrap();
        assert_close(&result, &[1.5, 2.5, 3.5, 4.5]);
    }

    #[test]
    fn smooths_a_noisy_signal() {
        let noisy = [10.0, 14.0, 9.0, 13.0, 10.0, 12.0];
        let smooth = simple_moving_average(&noisy, 3).unwrap();
        let spread = |v: &[f64]| {
            let max = v.iter().cloned().fold(f64::MIN, f64::max);
            let min = v.iter().cloned().fold(f64::MAX, f64::min);
            max - min
        };
        assert!(spread(&smooth) < spread(&noisy));
    }

    #[test]
    fn empty_data_gives_none() {
        assert_eq!(simple_moving_average(&[], 1), None);
    }

    #[test]
    fn rolling_sum_matches_direct_windows() {
        let data: Vec<f64> = (0..200).map(|i| ((i * 37) % 101) as f64 * 0.25).collect();
        let fast = simple_moving_average(&data, 7).unwrap();
        for (i, &v) in fast.iter().enumerate() {
            let direct: f64 = data[i..i + 7].iter().sum::<f64>() / 7.0;
            assert!((v - direct).abs() < 1e-9);
        }
    }
}
