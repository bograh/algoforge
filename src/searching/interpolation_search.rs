//! Interpolation search.
//!
//! Binary search always probes the midpoint. If the values are roughly evenly
//! spread, a better guess is the proportional position: if the target is 30% of
//! the way from the first value to the last, look 30% of the way into the range.
//! The probe is that linear interpolation, and the bounds are narrowed exactly as
//! in binary search, so the method never fails on correctness, only on speed.
//!
//! On uniformly distributed keys the expected number of probes is O(log log n).
//! Adversarial distributions, such as exponentially growing values, degrade it to
//! O(n).
//!
//! - Time: O(log log n) expected on uniform data, O(n) worst case
//! - Space: O(1)
//! - Requires a sorted slice of integers
/// Returns the index of an element equal to `target` in a sorted slice of integers.
///
/// The probe is computed in `i128`, so the full `i64` range is safe.
///
/// # Examples
///
/// ```
/// use algoforge::searching::interpolation_search::interpolation_search;
///
/// let v: Vec<i64> = (0..10).map(|i| i * 100).collect();
/// assert_eq!(interpolation_search(&v, 700), Some(7));
/// assert_eq!(interpolation_search(&v, 750), None);
/// ```
pub fn interpolation_search(data: &[i64], target: i64) -> Option<usize> {
    if data.is_empty() {
        return None;
    }
    let mut lo = 0;
    let mut hi = data.len() - 1;
    while lo <= hi && data[lo] <= target && target <= data[hi] {
        if data[lo] == data[hi] {
            return (data[lo] == target).then_some(lo);
        }
        // Guess the position from where the target falls between the two bounds.
        let span = i128::from(data[hi]) - i128::from(data[lo]);
        let offset = i128::from(target) - i128::from(data[lo]);
        let pos = lo + (offset * (hi - lo) as i128 / span) as usize;
        if data[pos] == target {
            return Some(pos);
        }
        if data[pos] < target {
            lo = pos + 1;
        } else {
            if pos == 0 {
                return None;
            }
            hi = pos - 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_data_is_found_at_every_position() {
        let v: Vec<i64> = (0..100).map(|i| i * 10).collect();
        for (i, x) in v.iter().enumerate() {
            assert_eq!(interpolation_search(&v, *x), Some(i));
        }
    }

    #[test]
    fn skewed_data_still_works() {
        let v = [1, 2, 3, 4, 5, 6, 7, 1000, 2000, 1_000_000];
        for (i, x) in v.iter().enumerate() {
            assert_eq!(interpolation_search(&v, *x), Some(i));
        }
        assert_eq!(interpolation_search(&v, 999), None);
    }

    #[test]
    fn missing_values_return_none() {
        let v = [10, 20, 30, 40];
        for t in [-5, 15, 25, 35, 45] {
            assert_eq!(interpolation_search(&v, t), None);
        }
    }

    #[test]
    fn empty_and_single_element() {
        assert_eq!(interpolation_search(&[], 3), None);
        assert_eq!(interpolation_search(&[3], 3), Some(0));
        assert_eq!(interpolation_search(&[3], 4), None);
    }

    #[test]
    fn duplicates_return_a_matching_index() {
        let v = [5, 5, 5, 5];
        let i = interpolation_search(&v, 5).expect("5 is present");
        assert_eq!(v[i], 5);
        assert_eq!(
            interpolation_search(&[1, 4, 4, 4, 9], 4).map(|i| [1, 4, 4, 4, 9][i]),
            Some(4)
        );
    }
    #[test]
    fn extreme_values_do_not_overflow() {
        let v = [i64::MIN, -1, 0, 1, i64::MAX];
        assert_eq!(interpolation_search(&v, i64::MIN), Some(0));
        assert_eq!(interpolation_search(&v, 0), Some(2));
        assert_eq!(interpolation_search(&v, i64::MAX), Some(4));
        assert_eq!(interpolation_search(&v, 2), None);
    }
}
