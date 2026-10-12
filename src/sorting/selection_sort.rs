//! Selection sort.
//!
//! Divides the slice into a sorted prefix and an unsorted suffix. On each pass
//! it finds the minimum of the suffix and swaps it into the first unsorted
//! position. Only one swap happens per pass, which makes it attractive when
//! writes are expensive, but the comparison count is the same for every input.
//!
//! - Time: O(n^2) best, average and worst
//! - Space: O(1)
//! - Stable: no (the swap can move equal elements past each other)

use std::cmp::Ordering;

/// Sorts a slice in ascending order by repeatedly selecting the minimum.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::selection_sort::selection_sort;
///
/// let mut v = vec![4, 1, 3, 2];
/// selection_sort(&mut v);
/// assert_eq!(v, [1, 2, 3, 4]);
/// ```
pub fn selection_sort<T: Ord>(data: &mut [T]) {
    selection_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using selection sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::selection_sort::selection_sort_by;
///
/// let mut v = vec![1, 5, 2];
/// selection_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [5, 2, 1]);
/// ```
pub fn selection_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    for start in 0..n {
        let mut min = start;
        for i in (start + 1)..n {
            if compare(&data[i], &data[min]) == Ordering::Less {
                min = i;
            }
        }
        if min != start {
            data.swap(start, min);
        }
    }
}

/// Sorts a slice by a key extracted from each element using selection sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::selection_sort::selection_sort_by_key;
///
/// let mut words = vec!["hello", "a", "xyz"];
/// selection_sort_by_key(&mut words, |w| w.len());
/// assert_eq!(words, ["a", "xyz", "hello"]);
/// ```
pub fn selection_sort_by_key<T, K, F>(data: &mut [T], mut key: F)
where
    K: Ord,
    F: FnMut(&T) -> K,
{
    selection_sort_by(data, |a, b| key(a).cmp(&key(b)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        selection_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        selection_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        selection_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        selection_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        selection_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x2545_F491_4F6C_DD1D;
        let mut v: Vec<u32> = (0..200)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 1000
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        selection_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn by_key_orders_by_extracted_key() {
        let mut v = vec!["ccc", "a", "bb", "dddd"];
        selection_sort_by_key(&mut v, |s| s.len());
        assert_eq!(v, ["a", "bb", "ccc", "dddd"]);
    }
}
