//! Equal-width histograms.
//!
//! The range `[min, max]` is cut into `bins` intervals of equal width, and each value
//! is counted in the interval that contains it. The maximum is placed in the last bin
//! so that every value is counted. `histogram_in_range` uses a fixed range and drops
//! values outside it. Spans below `EPSILON` count as a single value.
//!
//! - Time: O(n + bins) for n values
//! - Space: O(bins) for the counts

/// Spans narrower than this are treated as a single value.
const EPSILON: f64 = 1e-12;

/// Counts `values` into `bins` equal-width bins spanning the data's minimum and maximum.
///
/// The maximum falls into the last bin. Returns `None` for empty input or zero bins.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::histogram::histogram;
///
/// assert_eq!(histogram(&[1.0, 2.0, 3.0, 4.0], 2), Some(vec![2, 2]));
/// ```
pub fn histogram(values: &[f64], bins: usize) -> Option<Vec<usize>> {
    let mut lo = *values.first()?;
    let mut hi = lo;
    for &x in values {
        lo = lo.min(x);
        hi = hi.max(x);
    }
    histogram_in_range(values, lo, hi, bins)
}

/// Counts the values in `[lo, hi]` into `bins` equal-width bins. Values outside the range
/// are ignored.
///
/// Returns `None` if `bins` is zero, `lo` is greater than `hi`, or either bound is NaN.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::histogram::histogram_in_range;
///
/// assert_eq!(histogram_in_range(&[-1.0, 5.0, 12.0], 0.0, 10.0, 2), Some(vec![0, 1]));
/// ```
pub fn histogram_in_range(values: &[f64], lo: f64, hi: f64, bins: usize) -> Option<Vec<usize>> {
    if bins == 0 || lo.is_nan() || hi.is_nan() || lo > hi {
        return None;
    }
    let span = hi - lo;
    let mut counts = vec![0; bins];
    for &x in values.iter().filter(|&&x| (lo..=hi).contains(&x)) {
        let index = if span < EPSILON {
            0
        } else {
            (((x - lo) / span) * bins as f64) as usize
        };
        counts[index.min(bins - 1)] += 1;
    }
    Some(counts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_or_zero_bins_give_none() {
        assert_eq!(histogram(&[], 4), None);
        assert_eq!(histogram(&[1.0], 0), None);
    }

    #[test]
    fn spreads_consecutive_integers_evenly() {
        let values: Vec<f64> = (0..10).map(f64::from).collect();
        assert_eq!(histogram(&values, 5), Some(vec![2, 2, 2, 2, 2]));
    }

    #[test]
    fn maximum_lands_in_last_bin() {
        assert_eq!(histogram(&[0.0, 10.0], 2), Some(vec![1, 1]));
    }

    #[test]
    fn constant_data_fills_first_bin() {
        assert_eq!(histogram(&[3.0, 3.0, 3.0], 4), Some(vec![3, 0, 0, 0]));
    }

    #[test]
    fn range_version_ignores_values_outside() {
        let values = [-5.0, 0.0, 5.0, 10.0, 15.0];
        assert_eq!(histogram_in_range(&values, 0.0, 10.0, 2), Some(vec![1, 2]));
        assert_eq!(histogram_in_range(&values, 10.0, 0.0, 2), None);
        assert_eq!(histogram_in_range(&values, f64::NAN, 1.0, 2), None);
    }

    #[test]
    fn counts_sum_to_number_of_values() {
        let mut x: u64 = 5;
        let values: Vec<f64> = (0..500)
            .map(|_| {
                x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                (x >> 40) as f64
            })
            .collect();
        let counts = histogram(&values, 7).unwrap();
        assert_eq!(counts.len(), 7);
        assert_eq!(counts.iter().sum::<usize>(), 500);
    }
}
