//! Cocktail shaker sort.
//!
//! Also called bidirectional bubble sort. Plain bubble sort only moves large
//! elements rightwards and small ones leftwards one step per pass, so a small
//! element near the right end takes many passes to reach the front. Cocktail
//! shaker sort alternates a forward pass (carrying the largest value to the right)
//! and a backward pass (carrying the smallest value to the left), so both ends
//! are settled on every round.
//!
//! Each pass narrows the unsorted region from both sides. The loop stops as soon
//! as a full round makes no swaps.
//!
//! - Time: O(n^2) worst and average, O(n) best (already sorted input)
//! - Space: O(1)
//! - Stable: yes, swaps only happen between strictly out-of-order neighbours

use std::cmp::Ordering;

/// Sorts a slice in ascending order by alternating forward and backward bubble passes.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::cocktail_shaker_sort::cocktail_shaker_sort;
///
/// let mut v = vec![4, 8, 1, 6, 3];
/// cocktail_shaker_sort(&mut v);
/// assert_eq!(v, [1, 3, 4, 6, 8]);
/// ```
pub fn cocktail_shaker_sort<T: Ord>(data: &mut [T]) {
    cocktail_shaker_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using cocktail shaker sort.
///
/// Each forward pass parks the largest unsorted element at the right end and each
/// backward pass parks the smallest at the left, so the scanned range shrinks from
/// both sides.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::cocktail_shaker_sort::cocktail_shaker_sort_by;
///
/// let mut v = vec![1, 5, 2, 4];
/// cocktail_shaker_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [5, 4, 2, 1]);
/// ```
pub fn cocktail_shaker_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    if n < 2 {
        return;
    }
    // Inclusive bounds of the still-unsorted region.
    let (mut lo, mut hi) = (0, n - 1);
    let mut swapped = true;
    while swapped && lo < hi {
        swapped = false;
        for i in lo..hi {
            if compare(&data[i], &data[i + 1]) == Ordering::Greater {
                data.swap(i, i + 1);
                swapped = true;
            }
        }
        hi -= 1;
        for i in (lo..hi).rev() {
            if compare(&data[i], &data[i + 1]) == Ordering::Greater {
                data.swap(i, i + 1);
                swapped = true;
            }
        }
        lo += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        cocktail_shaker_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        cocktail_shaker_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        cocktail_shaker_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        cocktail_shaker_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        cocktail_shaker_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn is_stable() {
        let mut v = vec![(2, "a"), (1, "b"), (2, "c"), (1, "d")];
        cocktail_shaker_sort_by(&mut v, |x, y| x.0.cmp(&y.0));
        assert_eq!(v, [(1, "b"), (1, "d"), (2, "a"), (2, "c")]);
    }

    #[test]
    fn small_end_elements_move_in_one_round() {
        // A small value at the far right must reach the front in a single backward pass.
        let mut v = vec![2, 3, 4, 5, 6, 7, 8, 1];
        cocktail_shaker_sort(&mut v);
        assert_eq!(v, [1, 2, 3, 4, 5, 6, 7, 8]);
    }
}
