//! Bubble sort.
//!
//! Repeatedly walks the slice swapping adjacent out-of-order elements until a
//! pass makes no swaps. The scanned range shrinks to the position of the last
//! swap, so already-sorted input finishes in a single pass.
//!
//! - Time: O(n^2) worst and average, O(n) best
//! - Space: O(1)
//! - Stable: yes

use std::cmp::Ordering;

/// Sorts a slice in ascending order using bubble sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::bubble_sort::bubble_sort;
///
/// let mut v = vec![4, 1, 3, 2];
/// bubble_sort(&mut v);
/// assert_eq!(v, [1, 2, 3, 4]);
/// ```
pub fn bubble_sort<T: Ord>(data: &mut [T]) {
    bubble_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using bubble sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::bubble_sort::bubble_sort_by;
///
/// let mut v = vec![1, 5, 2];
/// bubble_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [5, 2, 1]);
/// ```
pub fn bubble_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    // Everything after the last swap of a pass is already in place.
    let mut end = data.len();
    while end > 1 {
        let mut last_swap = 0;
        for i in 1..end {
            if compare(&data[i - 1], &data[i]) == Ordering::Greater {
                data.swap(i - 1, i);
                last_swap = i;
            }
        }
        end = last_swap;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        bubble_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        bubble_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        bubble_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        bubble_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        bubble_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn is_stable() {
        let mut v = vec![(2, "a"), (1, "b"), (2, "c"), (1, "d")];
        bubble_sort_by(&mut v, |x, y| x.0.cmp(&y.0));
        assert_eq!(v, [(1, "b"), (1, "d"), (2, "a"), (2, "c")]);
    }
}
