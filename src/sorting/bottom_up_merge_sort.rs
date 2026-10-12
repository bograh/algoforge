//! Bottom-up merge sort.
//!
//! The iterative form of merge sort. Instead of recursing on halves, it treats
//! every element as a sorted run of width 1, then repeatedly merges adjacent
//! pairs of runs while doubling the width until one run covers the slice. The
//! merge step is the same as in top-down merge sort, so the result is stable.
//!
//! Skipping pairs whose boundary is already ordered means sorted input is handled
//! with a single comparison per pair and no buffer copies.
//!
//! - Time: O(n log n) worst, average and best
//! - Space: O(n) for the merge buffer, no recursion stack
//! - Stable: yes

use std::cmp::Ordering;

/// Sorts a slice in ascending order by merging runs of doubling width.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::bottom_up_merge_sort::bottom_up_merge_sort;
///
/// let mut v = vec![7, 2, 9, 4, 1];
/// bottom_up_merge_sort(&mut v);
/// assert_eq!(v, [1, 2, 4, 7, 9]);
/// ```
pub fn bottom_up_merge_sort<T: Ord + Clone>(data: &mut [T]) {
    bottom_up_merge_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using bottom-up merge sort.
///
/// A pair of runs whose boundary is already in order is left untouched, so
/// sorted input costs one comparison per pair at every width.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::bottom_up_merge_sort::bottom_up_merge_sort_by;
///
/// let mut v = vec![1, 5, 2];
/// bottom_up_merge_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [5, 2, 1]);
/// ```
pub fn bottom_up_merge_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let mut width = 1;
    while width < n {
        let mut start = 0;
        while start + width < n {
            let mid = start + width;
            let end = mid.saturating_add(width).min(n);
            if compare(&data[mid], &data[mid - 1]) == Ordering::Less {
                merge_runs(&mut data[start..end], width, &mut compare);
            }
            start = start.saturating_add(width.saturating_mul(2));
        }
        width = width.saturating_mul(2);
    }
}

/// Merges the sorted runs `run[..mid]` and `run[mid..]` in place.
fn merge_runs<T, F>(run: &mut [T], mid: usize, compare: &mut F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let mut merged = Vec::with_capacity(run.len());
    let (mut left, mut right) = (0, mid);
    while left < mid && right < run.len() {
        // Take from the right run only when it is strictly smaller, keeping the sort stable.
        if compare(&run[right], &run[left]) == Ordering::Less {
            merged.push(run[right].clone());
            right += 1;
        } else {
            merged.push(run[left].clone());
            left += 1;
        }
    }
    merged.extend_from_slice(&run[left..mid]);
    merged.extend_from_slice(&run[right..]);
    run.clone_from_slice(&merged);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        bottom_up_merge_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        bottom_up_merge_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        bottom_up_merge_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed_with_odd_length() {
        let mut v: Vec<i32> = (0..51).rev().collect();
        bottom_up_merge_sort(&mut v);
        assert_eq!(v, (0..51).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        bottom_up_merge_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn is_stable() {
        let mut v = vec![(2, "a"), (1, "b"), (2, "c"), (1, "d")];
        bottom_up_merge_sort_by(&mut v, |x, y| x.0.cmp(&y.0));
        assert_eq!(v, [(1, "b"), (1, "d"), (2, "a"), (2, "c")]);
    }

    #[test]
    fn sorted_input_needs_few_comparisons() {
        let mut calls = 0usize;
        let mut v: Vec<u32> = (0..1000).collect();
        bottom_up_merge_sort_by(&mut v, |a, b| {
            calls += 1;
            a.cmp(b)
        });
        assert_eq!(v, (0..1000).collect::<Vec<_>>());
        // Each pair of runs is checked once at its boundary, so the total stays below n per pass.
        assert!(calls < 2000, "made {calls} comparisons");
    }
}
