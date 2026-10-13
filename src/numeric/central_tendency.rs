//! Central tendency: mean, median and mode.
//!
//! - `mean` sums the values and divides by the count.
//! - `median` picks the middle value, averaging the two middle values for even
//!   lengths. It uses selection rather than a full sort.
//! - `mode` sorts references to the data and finds the longest run of equal values.
//!
//! Empty input returns `None`. Float results are compared with a tolerance in tests.
//!
//! - Time: `mean` O(n), `median` O(n) on average, `mode` O(n log n)
//! - Space: `median` O(n) for a copy, `mode` O(n) for references

/// Returns the arithmetic mean, or `None` for an empty slice.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::central_tendency::mean;
///
/// assert_eq!(mean(&[1.0, 2.0, 3.0, 4.0]), Some(2.5));
/// ```
pub fn mean(data: &[f64]) -> Option<f64> {
    if data.is_empty() {
        return None;
    }
    Some(data.iter().sum::<f64>() / data.len() as f64)
}

/// Returns the median, or `None` for an empty slice.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::central_tendency::median;
///
/// assert_eq!(median(&[4.0, 1.0, 3.0, 2.0]), Some(2.5));
/// ```
pub fn median(data: &[f64]) -> Option<f64> {
    if data.is_empty() {
        return None;
    }
    // Selection places the middle element in position without sorting the whole slice.
    let mut buf = data.to_vec();
    let mid = buf.len() / 2;
    let odd = buf.len() % 2 == 1;
    let (lower, &mut upper, _) = buf.select_nth_unstable_by(mid, f64::total_cmp);
    if odd {
        Some(upper)
    } else {
        // Everything left of `mid` is at most `upper`, so the largest of those is the
        // other middle value.
        let lower_max = lower.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        Some((lower_max + upper) / 2.0)
    }
}

/// Returns the most frequent value, or `None` for an empty slice.
///
/// Ties are broken by taking the smallest value.
///
/// # Examples
///
/// ```
/// use algoforge::numeric::central_tendency::mode;
///
/// assert_eq!(mode(&[1, 2, 2, 3, 3]), Some(2));
/// ```
pub fn mode<T: Ord + Clone>(data: &[T]) -> Option<T> {
    if data.is_empty() {
        return None;
    }
    let mut sorted: Vec<&T> = data.iter().collect();
    sorted.sort();
    let mut best = sorted[0];
    let mut best_count = 0;
    let mut start = 0;
    while start < sorted.len() {
        let mut end = start;
        while end < sorted.len() && sorted[end] == sorted[start] {
            end += 1;
        }
        // Runs are visited in ascending order, so a strict comparison keeps the smallest tie.
        if end - start > best_count {
            best_count = end - start;
            best = sorted[start];
        }
        start = end;
    }
    Some(best.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn empty_input_gives_none() {
        assert_eq!(mean(&[]), None);
        assert_eq!(median(&[]), None);
        assert_eq!(mode::<i32>(&[]), None);
    }

    #[test]
    fn mean_of_four_values() {
        assert!(close(mean(&[1.0, 2.0, 3.0, 4.0]).unwrap(), 2.5));
    }

    #[test]
    fn median_odd_and_even_lengths() {
        assert!(close(median(&[9.0, 1.0, 5.0]).unwrap(), 5.0));
        assert!(close(median(&[4.0, 1.0, 3.0, 2.0]).unwrap(), 2.5));
    }

    #[test]
    fn mode_breaks_ties_with_smallest_value() {
        assert_eq!(mode(&[1, 2, 2, 3, 3]), Some(2));
        assert_eq!(mode(&["b", "a", "b", "a", "c"]), Some("a"));
    }

    #[test]
    fn median_matches_sorted_reference() {
        let mut x: u64 = 7;
        let mut values = Vec::new();
        for _ in 0..101 {
            x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            values.push((x >> 40) as f64);
        }
        let mut sorted = values.clone();
        sorted.sort_by(f64::total_cmp);
        assert!(close(median(&values).unwrap(), sorted[50]));
        assert!(close(median(&[5.0, 1.0, 4.0, 2.0]).unwrap(), 3.0));
    }

    #[test]
    fn single_value_is_its_own_centre() {
        assert!(close(mean(&[7.5]).unwrap(), 7.5));
        assert!(close(median(&[7.5]).unwrap(), 7.5));
        assert_eq!(mode(&[7]), Some(7));
    }
}
