//! Odd-even sort.
//!
//! Also called brick sort. It is a parallel-friendly relative of bubble sort. Each
//! round has two phases: first every pair starting at an even index is compared and
//! swapped if out of order, then every pair starting at an odd index. Within a
//! phase the pairs are disjoint, so all their comparisons could run at once on
//! parallel hardware. The rounds repeat until a full round makes no swaps.
//!
//! On a single thread the algorithm is just as slow as bubble sort, but its
//! structure is what matters for SIMD and parallel implementations.
//!
//! - Time: O(n^2) worst and average, O(n) best (already sorted input)
//! - Space: O(1)
//! - Stable: yes, a swap only happens between strictly out-of-order neighbours

use std::cmp::Ordering;

/// Sorts a slice in ascending order by alternating compare-swaps on even and odd pairs.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::odd_even_sort::odd_even_sort;
///
/// let mut v = vec![6, 1, 4, 2, 5];
/// odd_even_sort(&mut v);
/// assert_eq!(v, [1, 2, 4, 5, 6]);
/// ```
pub fn odd_even_sort<T: Ord>(data: &mut [T]) {
    odd_even_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using odd-even sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::odd_even_sort::odd_even_sort_by;
///
/// let mut v = vec![1, 3, 2];
/// odd_even_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [3, 2, 1]);
/// ```
pub fn odd_even_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let mut sorted = false;
    while !sorted {
        sorted = true;
        // Phase 0 compares pairs starting at even indices, phase 1 at odd indices.
        for start in 0..2 {
            let mut i = start;
            while i + 1 < n {
                if compare(&data[i], &data[i + 1]) == Ordering::Greater {
                    data.swap(i, i + 1);
                    sorted = false;
                }
                i += 2;
            }
        }
    }
}

/// Sorts a slice by a key extracted from each element using odd-even sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::odd_even_sort::odd_even_sort_by_key;
///
/// let mut v = vec!["ccc", "a", "bb"];
/// odd_even_sort_by_key(&mut v, |s| s.len());
/// assert_eq!(v, ["a", "bb", "ccc"]);
/// ```
pub fn odd_even_sort_by_key<T, K, F>(data: &mut [T], mut key: F)
where
    K: Ord,
    F: FnMut(&T) -> K,
{
    odd_even_sort_by(data, |a, b| key(a).cmp(&key(b)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        odd_even_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        odd_even_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        odd_even_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        odd_even_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        odd_even_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x7F4A_7C15_9E37_79B9;
        let mut v: Vec<u32> = (0..101)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 40
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        odd_even_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn by_key_orders_by_extracted_key() {
        let mut v = vec![(9, 'x'), (2, 'y'), (5, 'z')];
        odd_even_sort_by_key(&mut v, |p| p.0);
        assert_eq!(v, [(2, 'y'), (5, 'z'), (9, 'x')]);
    }
}
