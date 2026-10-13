//! Pancake sort.
//!
//! Named after a cook who sorts a stack of pancakes by size. The only allowed
//! operation is flipping the top `k` pancakes, which here means reversing a prefix
//! of the slice. Each pass finds the largest unsorted element, flips it to the
//! front if needed, and then flips it down to the end of the unsorted region. The
//! unsorted region shrinks by one each pass.
//!
//! The algorithm is useful where the only available primitive is reversal, such as
//! certain hardware or network protocols. It is not efficient for ordinary arrays,
//! where a comparison-based sort is cheaper, but the flip count is bounded: at
//! most two flips per element.
//!
//! - Time: O(n^2) comparisons and reversals
//! - Space: O(1)
//! - Flips: at most 2(n - 1)
//! - Stable: no

use std::cmp::Ordering;

/// Sorts a slice in ascending order using only prefix reversals ("flips").
///
/// # Examples
///
/// ```
/// use algoforge::sorting::pancake_sort::pancake_sort;
///
/// let mut v = vec![3, 6, 1, 5, 2, 4];
/// pancake_sort(&mut v);
/// assert_eq!(v, [1, 2, 3, 4, 5, 6]);
/// ```
pub fn pancake_sort<T: Ord>(data: &mut [T]) {
    pancake_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using pancake sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::pancake_sort::pancake_sort_by;
///
/// let mut v = vec![2, 8, 4];
/// pancake_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [8, 4, 2]);
/// ```
pub fn pancake_sort_by<T, F>(data: &mut [T], compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    pancake_sort_core(data, compare);
}

/// Sorts a slice in ascending order and returns the number of flips performed.
///
/// Each pass uses at most two flips, so the result is at most `2 * (len - 1)`.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::pancake_sort::pancake_sort_count_flips;
///
/// let mut v = vec![1, 2, 3];
/// assert_eq!(pancake_sort_count_flips(&mut v), 0);
/// ```
pub fn pancake_sort_count_flips<T: Ord>(data: &mut [T]) -> usize {
    pancake_sort_core(data, |a, b| a.cmp(b))
}

/// Shared implementation. Returns the number of flips performed.
fn pancake_sort_core<T, F>(data: &mut [T], mut compare: F) -> usize
where
    F: FnMut(&T, &T) -> Ordering,
{
    let mut flips = 0;
    let mut size = data.len();
    while size > 1 {
        let max_index = (1..size).fold(0, |best, i| {
            if compare(&data[i], &data[best]) == Ordering::Greater {
                i
            } else {
                best
            }
        });
        if max_index != size - 1 {
            // Flip the maximum to the front, then flip it down to the end of the unsorted part.
            if max_index != 0 {
                data[..=max_index].reverse();
                flips += 1;
            }
            data[..size].reverse();
            flips += 1;
        }
        size -= 1;
    }
    flips
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        pancake_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        pancake_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        pancake_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        pancake_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        pancake_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x243F_6A88_85A3_08D3;
        let mut v: Vec<u32> = (0..120)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 70
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        pancake_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn flip_count_is_bounded_by_two_per_element() {
        let mut v: Vec<u32> = (0..64).rev().collect();
        let flips = pancake_sort_count_flips(&mut v);
        assert_eq!(v, (0..64).collect::<Vec<_>>());
        assert!(flips <= 2 * 63, "used {flips} flips");

        let mut sorted: Vec<u32> = (0..10).collect();
        assert_eq!(pancake_sort_count_flips(&mut sorted), 0);
    }
}
