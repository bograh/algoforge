//! Gnome sort.
//!
//! A simple exchange sort, sometimes described as a "garden gnome" sorting
//! flowerpots. The gnome walks forward while neighbours are in order. When it
//! finds a pair out of order, it swaps them and steps back one place to check the
//! element it moved, repeating until the pair is in order again. It finishes when
//! it walks off the end of the slice.
//!
//! The code is very short, and it is a useful teaching example of how the loop
//! invariant "the prefix before the cursor is sorted" is kept up. Its performance
//! matches insertion sort in the worst case because every swap is a single
//! adjacent exchange.
//!
//! - Time: O(n^2) worst and average, O(n) best (already sorted input)
//! - Space: O(1)
//! - Stable: yes, a swap only happens between strictly out-of-order neighbours

use std::cmp::Ordering;

/// Sorts a slice in ascending order by stepping forward and swapping backward when out of order.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::gnome_sort::gnome_sort;
///
/// let mut v = vec![3, 7, 1, 9, 2];
/// gnome_sort(&mut v);
/// assert_eq!(v, [1, 2, 3, 7, 9]);
/// ```
pub fn gnome_sort<T: Ord>(data: &mut [T]) {
    gnome_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using gnome sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::gnome_sort::gnome_sort_by;
///
/// let mut v = vec![1, 4, 2];
/// gnome_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [4, 2, 1]);
/// ```
pub fn gnome_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let mut i = 1;
    while i < n {
        if compare(&data[i - 1], &data[i]) == Ordering::Greater {
            data.swap(i - 1, i);
            // Step back to re-check the element that just moved left.
            i = (i - 1).max(1);
        } else {
            i += 1;
        }
    }
}

/// Sorts a slice by a key extracted from each element using gnome sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::gnome_sort::gnome_sort_by_key;
///
/// let mut v = vec!["hello", "a", "abc"];
/// gnome_sort_by_key(&mut v, |s| s.len());
/// assert_eq!(v, ["a", "abc", "hello"]);
/// ```
pub fn gnome_sort_by_key<T, K, F>(data: &mut [T], mut key: F)
where
    K: Ord,
    F: FnMut(&T) -> K,
{
    gnome_sort_by(data, |a, b| key(a).cmp(&key(b)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        gnome_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        gnome_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        gnome_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        gnome_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        gnome_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn is_stable() {
        let mut v = vec![(2, "a"), (1, "b"), (2, "c"), (1, "d")];
        gnome_sort_by(&mut v, |x, y| x.0.cmp(&y.0));
        assert_eq!(v, [(1, "b"), (1, "d"), (2, "a"), (2, "c")]);
    }

    #[test]
    fn by_key_orders_by_extracted_key() {
        let mut v = vec!["hello", "a", "abc"];
        gnome_sort_by_key(&mut v, |s| s.len());
        assert_eq!(v, ["a", "abc", "hello"]);
    }
}
