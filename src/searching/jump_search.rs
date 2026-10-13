//! Jump search.
//!
//! Splits the slice into blocks of length `m = ceil(sqrt(n))`. The search jumps
//! from block to block, comparing the last element of each block with the target,
//! until a block might contain it. It then scans that block linearly. Each block
//! is visited once, and at most `m` elements are scanned at the end.
//!
//! - Time: O(sqrt n) worst, average and best
//! - Space: O(1)
//! - Requires a sorted slice
use std::cmp::Ordering;

/// Like [`jump_search`], but `cmp(x)` gives the ordering of element `x`
/// relative to the target.
///
/// # Examples
///
/// ```
/// use algoforge::searching::jump_search::jump_search_by;
///
/// let desc = [9, 7, 5, 3];
/// assert_eq!(jump_search_by(&desc, |x| 7.cmp(x)), Some(1));
/// ```
pub fn jump_search_by<T, F>(data: &[T], mut cmp: F) -> Option<usize>
where
    F: FnMut(&T) -> Ordering,
{
    let n = data.len();
    if n == 0 {
        return None;
    }
    let mut step = 1;
    while step * step < n {
        step += 1;
    }
    let mut start = 0;
    while start < n && cmp(&data[(start + step).min(n) - 1]) == Ordering::Less {
        start += step;
    }
    let end = (start + step).min(n);
    (start..end).find(|&i| cmp(&data[i]) == Ordering::Equal)
}

/// Returns the index of an element equal to `target` in a slice sorted ascending.
///
/// # Examples
///
/// ```
/// use algoforge::searching::jump_search::jump_search;
///
/// let v = [1, 3, 5, 7, 9, 11, 13];
/// assert_eq!(jump_search(&v, &9), Some(4));
/// assert_eq!(jump_search(&v, &8), None);
/// ```
pub fn jump_search<T: Ord>(data: &[T], target: &T) -> Option<usize> {
    jump_search_by(data, |x| x.cmp(target))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_position_for_many_lengths() {
        for n in 0..40usize {
            let v: Vec<usize> = (0..n).map(|i| i * 2).collect();
            for (i, x) in v.iter().enumerate() {
                assert_eq!(jump_search(&v, x), Some(i), "n = {n}");
            }
            for t in (1..2 * n).step_by(2) {
                assert_eq!(jump_search(&v, &t), None, "n = {n}, t = {t}");
            }
        }
    }

    #[test]
    fn empty_slice_returns_none() {
        let empty: [i32; 0] = [];
        assert_eq!(jump_search(&empty, &3), None);
    }

    #[test]
    fn duplicates_return_a_matching_index() {
        let v = [1, 4, 4, 4, 4, 4, 9];
        let i = jump_search(&v, &4).expect("4 is present");
        assert_eq!(v[i], 4);
    }

    #[test]
    fn strings_are_searchable() {
        let v = ["apple", "banana", "cherry", "date", "fig"];
        assert_eq!(jump_search(&v, &"date"), Some(3));
        assert_eq!(jump_search(&v, &"grape"), None);
    }
    #[test]
    fn by_comparator_searches_descending_data() {
        let desc = [90, 70, 50, 30, 10];
        assert_eq!(jump_search_by(&desc, |x| 50.cmp(x)), Some(2));
        assert_eq!(jump_search_by(&desc, |x| 60.cmp(x)), None);
    }
}
