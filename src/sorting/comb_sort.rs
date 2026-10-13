//! Comb sort.
//!
//! An improvement on bubble sort. Bubble sort compares neighbours only, so small
//! values near the end of the slice travel one position per pass. Comb sort starts
//! by comparing elements a large gap apart and shrinks the gap by a factor of about
//! 1.3 each pass, which removes most of the inversions early. Once the gap reaches
//! 1 the algorithm behaves like bubble sort, but by then the slice is nearly sorted.
//!
//! The shrink factor 10/13 is a well-known empirical choice that avoids the
//! pathological case where the gap repeatedly stalls at a poor value.
//!
//! - Time: O(n^2) worst case, O(n log n) average in practice
//! - Space: O(1)
//! - Stable: no, long-distance swaps can reorder equal elements

use std::cmp::Ordering;

/// Sorts a slice in ascending order by comparing elements a shrinking gap apart.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::comb_sort::comb_sort;
///
/// let mut v = vec![8, 4, 1, 56, 3, -44, 23];
/// comb_sort(&mut v);
/// assert_eq!(v, [-44, 1, 3, 4, 8, 23, 56]);
/// ```
pub fn comb_sort<T: Ord>(data: &mut [T]) {
    comb_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using comb sort.
///
/// The gap shrinks by a factor of about 1.3 per pass. It is computed as
/// `gap * 10 / 13` without forming the product, so huge slices cannot overflow.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::comb_sort::comb_sort_by;
///
/// let mut v = vec![2, 9, 5];
/// comb_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [9, 5, 2]);
/// ```
pub fn comb_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let mut gap = n;
    let mut swapped = true;
    while gap > 1 || swapped {
        gap = shrink(gap);
        swapped = false;
        for i in 0..n.saturating_sub(gap) {
            if compare(&data[i], &data[i + gap]) == Ordering::Greater {
                data.swap(i, i + gap);
                swapped = true;
            }
        }
    }
}

/// Returns `gap * 10 / 13` (never below 1) computed without overflow.
fn shrink(gap: usize) -> usize {
    ((gap / 13) * 10 + (gap % 13) * 10 / 13).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        comb_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        comb_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        comb_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        comb_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        comb_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x510E_527F_ADE6_82D1;
        let mut v: Vec<u32> = (0..300)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 500
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        comb_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn shrink_matches_exact_ratio_and_stops_at_one() {
        assert_eq!(shrink(13), 10);
        assert_eq!(shrink(100), 76);
        assert_eq!(shrink(1), 1);
        assert_eq!(shrink(2), 1);
        let mut gap = usize::MAX;
        for _ in 0..200 {
            gap = shrink(gap);
        }
        assert_eq!(gap, 1);
    }
}
