//! Percentiles with linear interpolation.
//!
//! The `p`-th percentile sits at rank `p / 100 * (n - 1)` in the sorted data. When
//! the rank falls between two samples, the result is interpolated linearly between
//! them. This matches the default method of NumPy and R type 7.
//!
//! - Time: O(n log n) for the sort, shared by `quartiles`
//! - Space: O(n) for the sorted copy

/// Returns the `p`-th percentile (0 to 100) of `data` using linear interpolation.
///
/// Returns `None` for empty input or when `p` is outside `0..=100`.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::percentile::percentile;
///
/// assert_eq!(percentile(&[1.0, 2.0, 3.0, 4.0], 50.0), Some(2.5));
/// ```
pub fn percentile(data: &[f64], p: f64) -> Option<f64> {
    if data.is_empty() || !(0.0..=100.0).contains(&p) {
        return None;
    }
    let mut sorted = data.to_vec();
    sorted.sort_by(f64::total_cmp);
    Some(percentile_sorted(&sorted, p))
}

/// Returns the `p`-th percentile of data that is already sorted and non-empty.
fn percentile_sorted(sorted: &[f64], p: f64) -> f64 {
    let rank = p / 100.0 * (sorted.len() - 1) as f64;
    let lo = rank.floor() as usize;
    let hi = rank.ceil() as usize;
    let frac = rank - rank.floor();
    sorted[lo] + (sorted[hi] - sorted[lo]) * frac
}

/// Returns the first, second and third quartiles (25th, 50th and 75th percentiles).
///
/// The data is sorted once and shared by all three lookups. Returns `None` for empty input.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::percentile::quartiles;
///
/// assert_eq!(quartiles(&[1.0, 2.0, 3.0, 4.0, 5.0]), Some([2.0, 3.0, 4.0]));
/// ```
pub fn quartiles(data: &[f64]) -> Option<[f64; 3]> {
    if data.is_empty() {
        return None;
    }
    let mut sorted = data.to_vec();
    sorted.sort_by(f64::total_cmp);
    Some([
        percentile_sorted(&sorted, 25.0),
        percentile_sorted(&sorted, 50.0),
        percentile_sorted(&sorted, 75.0),
    ])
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
    fn quartiles_of_eight_values() {
        let q = quartiles(&[8.0, 1.0, 7.0, 2.0, 6.0, 3.0, 5.0, 4.0]).unwrap();
        assert!(close(q[0], 2.75));
        assert!(close(q[1], 4.5));
        assert!(close(q[2], 6.25));
        assert_eq!(quartiles(&[]), None);
    }

    #[test]
    fn input_order_does_not_matter() {
        assert!(close(
            percentile(&[5.0, 1.0, 4.0, 2.0, 3.0], 75.0).unwrap(),
            4.0
        ));
    }
}
