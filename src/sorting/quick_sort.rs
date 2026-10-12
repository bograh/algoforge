//! Quicksort.
//!
//! Partitions the slice around a pivot so that everything smaller lands to its
//! left and everything else to its right, then recurses on both sides. This
//! implementation uses the Lomuto partition scheme with a median-of-three pivot.
//! The median of the first, middle and last elements is moved to the end before
//! each partition, which avoids the quadratic case on sorted and reversed input.
//! Recursion always descends into the smaller side and loops on the larger one,
//! so stack depth is O(log n).
//!
//! - Time: O(n log n) average, O(n^2) worst case (for example, many equal keys)
//! - Space: O(log n) stack
//! - Stable: no, partitioning moves equal elements past each other

use std::cmp::Ordering;

/// Sorts a slice in ascending order using quicksort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::quick_sort::quick_sort;
///
/// let mut v = vec![8, 3, 9, 1, 4];
/// quick_sort(&mut v);
/// assert_eq!(v, [1, 3, 4, 8, 9]);
/// ```
pub fn quick_sort<T: Ord>(data: &mut [T]) {
    quick_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using quicksort.
///
/// Uses a median-of-three pivot so sorted and reversed input split evenly, and
/// recurses into the smaller partition so stack depth stays O(log n).
///
/// # Examples
///
/// ```
/// use algoforge::sorting::quick_sort::quick_sort_by;
///
/// let mut v = vec![2, 7, 4];
/// quick_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [7, 4, 2]);
/// ```
pub fn quick_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    quick_sort_rec(data, &mut compare);
}

/// Recursive worker that shares one comparator across every level of the split.
fn quick_sort_rec<T, F>(mut data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    while data.len() > 1 {
        choose_pivot_to_end(data, compare);
        let p = partition(data, compare);
        let (left, right) = data.split_at_mut(p);
        let right = &mut right[1..];
        if left.len() < right.len() {
            quick_sort_rec(left, compare);
            data = right;
        } else {
            quick_sort_rec(right, compare);
            data = left;
        }
    }
}

/// Moves the median of the first, middle and last elements to the last position.
fn choose_pivot_to_end<T, F>(data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let last = data.len() - 1;
    let mid = last / 2;
    if compare(&data[mid], &data[0]) == Ordering::Less {
        data.swap(mid, 0);
    }
    if compare(&data[last], &data[0]) == Ordering::Less {
        data.swap(last, 0);
    }
    if compare(&data[last], &data[mid]) == Ordering::Less {
        data.swap(last, mid);
    }
    // Now data[0] <= data[mid] <= data[last], so the median sits at mid.
    data.swap(mid, last);
}

/// Lomuto partition using the last element as pivot. Returns the pivot's final index.
fn partition<T, F>(data: &mut [T], compare: &mut F) -> usize
where
    F: FnMut(&T, &T) -> Ordering,
{
    let last = data.len() - 1;
    let mut store = 0;
    for i in 0..last {
        if compare(&data[i], &data[last]) == Ordering::Less {
            data.swap(i, store);
            store += 1;
        }
    }
    data.swap(store, last);
    store
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        quick_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        quick_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        quick_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        quick_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        quick_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0xD1B5_4A32_D192_ED03;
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
        quick_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn large_sorted_and_equal_inputs_do_not_blow_the_stack() {
        let mut sorted: Vec<u32> = (0..20_000).collect();
        quick_sort(&mut sorted);
        assert_eq!(sorted, (0..20_000).collect::<Vec<_>>());

        let mut equal = vec![3u8; 2_000];
        quick_sort(&mut equal);
        assert!(equal.iter().all(|&x| x == 3));
    }
}
