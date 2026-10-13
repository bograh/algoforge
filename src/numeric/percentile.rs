//! Percentiles with linear interpolation.

/// Returns the `p`-th percentile (0 to 100) of `data` using linear interpolation.
///
/// Returns `None` for empty input or when `p` is outside `0..=100`.
pub fn percentile(data: &[f64], p: f64) -> Option<f64> {
    if data.is_empty() || !(0.0..=100.0).contains(&p) {
        return None;
    }
    let mut sorted = data.to_vec();
    sorted.sort_by(f64::total_cmp);
    let rank = p / 100.0 * (sorted.len() - 1) as f64;
    let lo = rank.floor() as usize;
    let hi = rank.ceil() as usize;
    let frac = rank - rank.floor();
    Some(sorted[lo] + (sorted[hi] - sorted[lo]) * frac)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn empty_or_out_of_range_gives_none() {
        assert_eq!(percentile(&[], 50.0), None);
        assert_eq!(percentile(&[1.0], 101.0), None);
        assert_eq!(percentile(&[1.0], -0.5), None);
        assert_eq!(percentile(&[1.0], f64::NAN), None);
    }

    #[test]
    fn endpoints_return_min_and_max() {
        let data = [1.0, 2.0, 3.0, 4.0, 5.0];
        assert!(close(percentile(&data, 0.0).unwrap(), 1.0));
        assert!(close(percentile(&data, 50.0).unwrap(), 3.0));
        assert!(close(percentile(&data, 100.0).unwrap(), 5.0));
    }

    #[test]
    fn interpolates_between_neighbours() {
        assert!(close(percentile(&[1.0, 2.0, 3.0, 4.0], 50.0).unwrap(), 2.5));
        assert!(close(
            percentile(&[1.0, 2.0, 3.0, 4.0, 5.0], 25.0).unwrap(),
            2.0
        ));
    }

    #[test]
    fn input_order_does_not_matter() {
        assert!(close(
            percentile(&[5.0, 1.0, 4.0, 2.0, 3.0], 75.0).unwrap(),
            4.0
        ));
    }
}
