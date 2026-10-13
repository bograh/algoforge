//! Pearson correlation coefficient.
//!
//! The Pearson coefficient is the covariance of `x` and `y` divided by the product of
//! their standard deviations, so it measures linear association and is unchanged by
//! scaling or shifting either series. `spearman` applies the same formula to ranks, so
//! it measures monotone association.
//!
//! - Time: O(n) for `correlation`, O(n log n) for `spearman` (ranking)
//! - Space: O(1) for `correlation`, O(n) for `spearman`
//! - Stability: means are computed first and deviations are summed, so the result is
//!   stable for large offsets
//!
use std::cmp::Ordering;

/// Below this sum of squared deviations a series is treated as constant.
const EPSILON: f64 = 1e-12;

/// Returns the Spearman rank correlation: the Pearson correlation of the ranks.
///
/// Tied values share the average of their ranks. Returns the same `None` cases as
/// [`correlation`].
///
/// # Examples
///
/// ```
/// use algoforge::numeric::pearson_correlation::spearman;
///
/// let r = spearman(&[1.0, 2.0, 3.0], &[1.0, 4.0, 9.0]).unwrap();
/// assert!((r - 1.0).abs() < 1e-12);
/// ```
pub fn spearman(x: &[f64], y: &[f64]) -> Option<f64> {
    if x.len() != y.len() {
        return None;
    }
    correlation(&ranks(x), &ranks(y))
}

/// Returns the 1-based rank of each value, with tied values sharing their average rank.
fn ranks(data: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..data.len()).collect();
    order.sort_by(|&a, &b| data[a].total_cmp(&data[b]));
    let mut ranks = vec![0.0; data.len()];
    let mut start = 0;
    while start < order.len() {
        let mut end = start;
        while end + 1 < order.len()
            && data[order[end + 1]].total_cmp(&data[order[start]]) == Ordering::Equal
        {
            end += 1;
        }
        // Positions start..=end hold equal values with 1-based ranks start+1..=end+1.
        let average = (start + end) as f64 / 2.0 + 1.0;
        for &index in &order[start..=end] {
            ranks[index] = average;
        }
        start = end + 1;
    }
    ranks
}

/// Returns the Pearson correlation of `x` and `y`, in the range -1 to 1.
///
/// Returns `None` if the lengths differ, there are fewer than two pairs, or either series
/// has (near-)zero variance.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::pearson_correlation::correlation;
///
/// let r = correlation(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0]).unwrap();
/// assert!((r - 1.0).abs() < 1e-12);
/// ```
pub fn correlation(x: &[f64], y: &[f64]) -> Option<f64> {
    if x.len() != y.len() || x.len() < 2 {
        return None;
    }
    let n = x.len() as f64;
    let mean_x = x.iter().sum::<f64>() / n;
    let mean_y = y.iter().sum::<f64>() / n;
    let mut sxy = 0.0;
    let mut sxx = 0.0;
    let mut syy = 0.0;
    for (&a, &b) in x.iter().zip(y) {
        let dx = a - mean_x;
        let dy = b - mean_y;
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    if sxx < EPSILON || syy < EPSILON {
        return None;
    }
    Some((sxy / (sxx.sqrt() * syy.sqrt())).clamp(-1.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn perfect_positive_and_negative_lines() {
        let x = [1.0, 2.0, 3.0, 4.0];
        assert!(close(correlation(&x, &[2.0, 4.0, 6.0, 8.0]).unwrap(), 1.0));
        assert!(close(correlation(&x, &[8.0, 6.0, 4.0, 2.0]).unwrap(), -1.0));
    }

    #[test]
    fn known_partial_correlation() {
        // Means are 3 and 3, the sums of products are 8, and both sums of squares are 10.
        let r = correlation(&[1.0, 2.0, 3.0, 4.0, 5.0], &[2.0, 1.0, 4.0, 3.0, 5.0]);
        assert!(close(r.unwrap(), 0.8));
    }

    #[test]
    fn rejects_bad_shapes() {
        assert_eq!(correlation(&[1.0, 2.0], &[1.0]), None);
        assert_eq!(correlation(&[1.0], &[1.0]), None);
        assert_eq!(correlation(&[], &[]), None);
    }

    #[test]
    fn ranks_share_average_for_ties() {
        assert_eq!(ranks(&[1.0, 1.0, 2.0]), vec![1.5, 1.5, 3.0]);
        assert_eq!(ranks(&[3.0, 1.0, 2.0]), vec![3.0, 1.0, 2.0]);
    }

    #[test]
    fn spearman_is_one_for_any_monotone_relation() {
        let r = spearman(&[1.0, 2.0, 3.0], &[1.0, 4.0, 9.0]).unwrap();
        assert!(close(r, 1.0));
        assert_eq!(spearman(&[1.0, 2.0], &[1.0]), None);
    }

    #[test]
    fn rejects_constant_series() {
        assert_eq!(correlation(&[3.0, 3.0, 3.0], &[1.0, 2.0, 3.0]), None);
    }
}
