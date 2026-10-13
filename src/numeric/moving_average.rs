//! Simple moving average of a series.

/// Returns the simple moving average of `data` over windows of length `window`.
///
/// The result has `data.len() - window + 1` values. Returns `None` if `window` is
/// zero or longer than `data`.
pub fn simple_moving_average(data: &[f64], window: usize) -> Option<Vec<f64>> {
    if window == 0 || window > data.len() {
        return None;
    }
    let w = window as f64;
    Some(
        data.windows(window)
            .map(|chunk| chunk.iter().sum::<f64>() / w)
            .collect(),
    )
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
}
