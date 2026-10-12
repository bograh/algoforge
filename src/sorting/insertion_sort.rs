//! Insertion sort.
//!
//! Grows a sorted prefix one element at a time. Each new element is moved left
//! past every larger element in the prefix and placed where it belongs. The
//! work is proportional to the number of inversions, so nearly sorted input is
//! handled in close to linear time.
//!
//! - Time: O(n^2) worst and average, O(n) best (already sorted input)
//! - Space: O(1)
//! - Stable: yes, because an element only moves past strictly greater neighbours

use std::cmp::Ordering;

/// Sorts a slice in ascending order by inserting each element into a sorted prefix.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::insertion_sort::insertion_sort;
///
/// let mut v = vec![4, 1, 3, 2];
/// insertion_sort(&mut v);
/// assert_eq!(v, [1, 2, 3, 4]);
/// ```
pub fn insertion_sort<T: Ord>(data: &mut [T]) {
    insertion_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using insertion sort.
///
/// Elements are moved with a single hole-based shift instead of repeated swaps,
/// so each insertion writes once per position it passes.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::insertion_sort::insertion_sort_by;
///
/// let mut v = vec![1, 5, 2];
/// insertion_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [5, 2, 1]);
/// ```
pub fn insertion_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    for i in 1..data.len() {
        if compare(&data[i - 1], &data[i]) != Ordering::Greater {
            continue;
        }
        let mut j = i;
        while j > 0 && compare(&data[j - 1], &data[i]) == Ordering::Greater {
            j -= 1;
        }
        data[j..=i].rotate_right(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        insertion_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        insertion_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        insertion_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        insertion_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        insertion_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn is_stable() {
        let mut v = vec![(2, "a"), (1, "b"), (2, "c"), (1, "d")];
        insertion_sort_by(&mut v, |x, y| x.0.cmp(&y.0));
        assert_eq!(v, [(1, "b"), (1, "d"), (2, "a"), (2, "c")]);
    }

    #[test]
    fn already_sorted_input_is_unchanged() {
        let mut v: Vec<u8> = (0..100).collect();
        let before = v.clone();
        insertion_sort(&mut v);
        assert_eq!(v, before);
    }
}
