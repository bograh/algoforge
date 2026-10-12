//! Shell sort.
//!
//! Generalised insertion sort. The slice is treated as several interleaved
//! subsequences separated by a gap; each subsequence is insertion sorted, and
//! the gap shrinks until it reaches 1, where a final plain insertion pass
//! finishes the job. Large early gaps move elements long distances cheaply,
//! so the last pass only has to fix small local disorder.
//!
//! The gap sequence controls performance. This module uses Knuth's sequence
//! `h = 3h + 1`, which gives roughly O(n^(3/2)) worst-case time.
//!
//! - Time: O(n^(3/2)) worst case with this gap sequence, O(n log^2 n) average
//! - Space: O(1)
//! - Stable: no, equal elements can pass each other across large gaps

use std::cmp::Ordering;

/// Sorts a slice in ascending order using Shell sort with Knuth's gap sequence.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::shell_sort::shell_sort;
///
/// let mut v = vec![9, 4, 7, 1, 8, 2];
/// shell_sort(&mut v);
/// assert_eq!(v, [1, 2, 4, 7, 8, 9]);
/// ```
pub fn shell_sort<T: Ord>(data: &mut [T]) {
    shell_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using Shell sort with Knuth's gap sequence.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::shell_sort::shell_sort_by;
///
/// let mut v = vec![3, 9, 1, 6];
/// shell_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [9, 6, 3, 1]);
/// ```
pub fn shell_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let mut gap = knuth_gap(n);
    while gap > 0 {
        for i in gap..n {
            let mut j = i;
            while j >= gap && compare(&data[j - gap], &data[j]) == Ordering::Greater {
                data.swap(j - gap, j);
                j -= gap;
            }
        }
        gap /= 3;
    }
}

/// Largest gap of the form (3^k - 1) / 2 that does not exceed `n / 3`, at least 1.
///
/// Growth stops before the next term would overflow `usize`, so very large
/// slices still get a valid gap rather than wrapping around.
fn knuth_gap(n: usize) -> usize {
    let mut gap = 1usize;
    while let Some(next) = gap.checked_mul(3).and_then(|g| g.checked_add(1)) {
        if next > n / 3 {
            break;
        }
        gap = next;
    }
    gap
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        shell_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        shell_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        shell_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        shell_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        shell_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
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
        shell_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn knuth_gap_sequence_values() {
        assert_eq!(knuth_gap(0), 1);
        assert_eq!(knuth_gap(5), 1);
        assert_eq!(knuth_gap(10), 1);
        assert_eq!(knuth_gap(100), 13);
        assert!(knuth_gap(usize::MAX) > 0);
    }
}
