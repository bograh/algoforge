//! Count occurrences.
//!
//! In a sorted slice, all copies of a value form one contiguous run. Its start is
//! the first position not less than the value, and its end is the first position
//! greater than the value. Two lower-bound style searches locate both ends, and the
//! count is their difference.
//!
//! - Time: O(log n)
//! - Space: O(1)
use std::cmp::Ordering;

/// Like [`count_occurrences`], but `cmp(x)` gives the ordering of element `x`
/// relative to the target. The slice must be sorted to match that ordering.
///
/// # Examples
///
/// ```
/// use algoforge::searching::count_occurrences::count_occurrences_by;
///
/// let desc = [9, 7, 7, 4];
/// assert_eq!(count_occurrences_by(&desc, |x| 7.cmp(x)), 2);
/// ```
pub fn count_occurrences_by<T, F>(data: &[T], mut cmp: F) -> usize
where
    F: FnMut(&T) -> Ordering,
{
    let start = first_where(data, |x| cmp(x) == Ordering::Less);
    let end = first_where(data, |x| cmp(x) != Ordering::Greater);
    end - start
}

/// Returns how many elements of the sorted slice `data` equal `target`.
///
/// # Examples
///
/// ```
/// use algoforge::searching::count_occurrences::count_occurrences;
///
/// let v = [1, 2, 2, 2, 3];
/// assert_eq!(count_occurrences(&v, &2), 3);
/// assert_eq!(count_occurrences(&v, &4), 0);
/// ```
pub fn count_occurrences<T: Ord>(data: &[T], target: &T) -> usize {
    count_occurrences_by(data, |x| x.cmp(target))
}

/// Returns the first index for which `before` is false. `before` must be true on a
/// prefix of the slice and false on the rest.
fn first_where<T, F>(data: &[T], mut before: F) -> usize
where
    F: FnMut(&T) -> bool,
{
    let mut lo = 0;
    let mut hi = data.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if before(&data[mid]) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_duplicate_runs() {
        let v = [1, 2, 2, 2, 3, 5, 5];
        assert_eq!(count_occurrences(&v, &2), 3);
        assert_eq!(count_occurrences(&v, &5), 2);
        assert_eq!(count_occurrences(&v, &1), 1);
    }

    #[test]
    fn absent_values_count_zero() {
        let v = [1, 2, 4, 8];
        assert_eq!(count_occurrences(&v, &3), 0);
        assert_eq!(count_occurrences(&v, &0), 0);
        assert_eq!(count_occurrences(&v, &9), 0);
    }

    #[test]
    fn empty_slice_counts_zero() {
        let empty: [i32; 0] = [];
        assert_eq!(count_occurrences(&empty, &1), 0);
    }

    #[test]
    fn works_on_strings() {
        let words = ["apple", "fig", "fig", "fig", "plum"];
        assert_eq!(count_occurrences(&words, &"fig"), 3);
        assert_eq!(count_occurrences(&words, &"pear"), 0);
    }
    #[test]
    fn by_comparator_counts_descending_runs() {
        let desc = [9, 7, 7, 4, 1];
        assert_eq!(count_occurrences_by(&desc, |x| 7.cmp(x)), 2);
        assert_eq!(count_occurrences_by(&desc, |x| 5.cmp(x)), 0);
    }
}
