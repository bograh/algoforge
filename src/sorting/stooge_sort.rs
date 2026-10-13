//! Stooge sort.
//!
//! A deliberately inefficient but correct recursive sort, included as a classic
//! example of divide and conquer that gets the recursion wrong on purpose. For a
//! slice of length n, it:
//!
//! 1. ensures the first and last elements are in order;
//! 2. recursively sorts the first ceil(2n/3) elements;
//! 3. recursively sorts the last ceil(2n/3) elements;
//! 4. recursively sorts the first ceil(2n/3) elements again.
//!
//! The overlap guarantees that the largest third ends up at the back. Each call
//! performs three recursive calls on two-thirds of the input, which gives a running
//! time of about n^(log 3 / log 1.5), roughly n^2.71. A linear scan at the start
//! returns early on already sorted input, which is the common case when a caller
//! is only checking.
//!
//! - Time: O(n^2.71) worst case, O(n) when the input is already sorted
//! - Space: O(log n) stack, since recursion halves the problem width
//! - Stable: no

use std::cmp::Ordering;

/// Sorts a slice in ascending order by recursively sorting overlapping two-thirds.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::stooge_sort::stooge_sort;
///
/// let mut v = vec![2, 9, 4, 1, 7];
/// stooge_sort(&mut v);
/// assert_eq!(v, [1, 2, 4, 7, 9]);
/// ```
pub fn stooge_sort<T: Ord>(data: &mut [T]) {
    stooge_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using stooge sort.
///
/// A slice that is already in order is detected with one linear scan and returned
/// immediately, which avoids the expensive recursion for sorted input.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::stooge_sort::stooge_sort_by;
///
/// let mut v = vec![3, 1, 2];
/// stooge_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [3, 2, 1]);
/// ```
pub fn stooge_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    stooge_rec(data, &mut compare);
}

/// Recursive worker that shares one comparator across every level of the split.
fn stooge_rec<T, F>(data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    if n < 2 {
        return;
    }
    if data
        .windows(2)
        .all(|w| compare(&w[0], &w[1]) != Ordering::Greater)
    {
        return;
    }
    if compare(&data[0], &data[n - 1]) == Ordering::Greater {
        data.swap(0, n - 1);
    }
    if n > 2 {
        let third = n / 3;
        let keep = n - third; // ceil(2n / 3)
        stooge_rec(&mut data[..keep], compare);
        stooge_rec(&mut data[third..], compare);
        stooge_rec(&mut data[..keep], compare);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        stooge_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        stooge_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        stooge_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..30).rev().collect();
        stooge_sort(&mut v);
        assert_eq!(v, (0..30).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        stooge_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x13198A2E_03707344;
        let mut v: Vec<u32> = (0..60)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 30
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        stooge_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn already_sorted_input_is_left_alone() {
        let mut calls = 0usize;
        let mut v: Vec<u32> = (0..100).collect();
        stooge_sort_by(&mut v, |a, b| {
            calls += 1;
            a.cmp(b)
        });
        assert_eq!(v, (0..100).collect::<Vec<_>>());
        // One linear scan over 99 adjacent pairs, and no recursion.
        assert_eq!(calls, 99);
    }
}
