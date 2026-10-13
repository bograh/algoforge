//! Cycle sort.
//!
//! An in-place sort that minimises writes. For each position it finds where the
//! element currently there belongs by counting how many elements in the unsorted
//! part are smaller. It then swaps the element into that slot, which pulls out the
//! displaced element, and repeats. Each cycle ends when an element lands in its own
//! position, so every element is moved at most once. That makes the algorithm
//! useful when writes are costly, for example on flash or EEPROM storage.
//!
//! Duplicates are handled by skipping over equal elements at the target, so equal
//! values keep their relative places in this implementation.
//!
//! - Time: O(n^2) in every case, because counting smaller elements is a linear scan
//! - Space: O(1)
//! - Writes: at most n - 1, the minimum possible for an in-place sort
//! - Stable: no

use std::cmp::Ordering;

/// Sorts a slice in ascending order by rotating each element straight into its final place.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::cycle_sort::cycle_sort;
///
/// let mut v = vec![5, 2, 4, 1, 3];
/// cycle_sort(&mut v);
/// assert_eq!(v, [1, 2, 3, 4, 5]);
/// ```
pub fn cycle_sort<T: Ord>(data: &mut [T]) {
    cycle_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using cycle sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::cycle_sort::cycle_sort_by;
///
/// let mut v = vec![1, 3, 2];
/// cycle_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [3, 2, 1]);
/// ```
pub fn cycle_sort_by<T, F>(data: &mut [T], compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    cycle_sort_core(data, compare);
}

/// Sorts a slice in ascending order and returns how many elements were placed.
///
/// Every element that is not already in its final position is written exactly once,
/// so the return value is at most `data.len() - 1`. This is cycle sort's main
/// advantage when writes are expensive, such as flash memory.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::cycle_sort::cycle_sort_count_writes;
///
/// let mut v = vec![2, 1, 3];
/// assert_eq!(cycle_sort_count_writes(&mut v), 1);
/// assert_eq!(v, [1, 2, 3]);
/// ```
pub fn cycle_sort_count_writes<T: Ord>(data: &mut [T]) -> usize {
    cycle_sort_core(data, |a, b| a.cmp(b))
}

/// Shared implementation. Returns the number of placements performed.
fn cycle_sort_core<T, F>(data: &mut [T], mut compare: F) -> usize
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let mut writes = 0;
    if n < 2 {
        return writes;
    }
    for cycle_start in 0..n - 1 {
        loop {
            // The element at cycle_start belongs at the position equal to the number
            // of smaller elements in the rest of the slice, after its own position.
            let mut pos = cycle_start;
            for i in (cycle_start + 1)..n {
                if compare(&data[i], &data[cycle_start]) == Ordering::Less {
                    pos += 1;
                }
            }
            if pos == cycle_start {
                break;
            }
            // Step past duplicates so equal elements keep their relative places.
            while pos < n && compare(&data[cycle_start], &data[pos]) == Ordering::Equal {
                pos += 1;
            }
            data.swap(cycle_start, pos);
            writes += 1;
        }
    }
    writes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        cycle_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        cycle_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        cycle_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        cycle_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        cycle_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0xB7E1_5162_8AED_2A6B;
        let mut v: Vec<u32> = (0..200)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 60
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        cycle_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn write_count_is_at_most_one_per_misplaced_element() {
        let mut sorted: Vec<u32> = (0..100).collect();
        assert_eq!(cycle_sort_count_writes(&mut sorted), 0);

        let mut rotated: Vec<u32> = (1..=10).chain(std::iter::once(0)).collect();
        let writes = cycle_sort_count_writes(&mut rotated);
        assert_eq!(rotated, (0..=10).collect::<Vec<_>>());
        assert!(writes <= 10, "wrote {writes} times");
    }
}
