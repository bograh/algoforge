//! Dual-pivot quicksort.
//!
//! Partitions the slice around two pivots into three ranges: below the smaller
//! pivot, between the pivots, and above the larger one. The two pivots are the
//! first and last elements after they are ordered, and the scan moves values
//! into place from both ends of the middle range. Each recursive call works on
//! one of the three ranges, and the pivots are never revisited.
//!
//! Partitions shorter than 27 elements are finished with insertion sort, where
//! the partitioning overhead is no longer worth paying.
//!
//! - Time: O(n log n) average, O(n^2) worst case on adversarial input
//! - Space: O(log n) stack
//! - Stable: no

use std::cmp::Ordering;

/// Sorts a slice in ascending order using dual-pivot quicksort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::dual_pivot_quick_sort::dual_pivot_quick_sort;
///
/// let mut v = vec![9, 2, 7, 4, 5];
/// dual_pivot_quick_sort(&mut v);
/// assert_eq!(v, [2, 4, 5, 7, 9]);
/// ```
pub fn dual_pivot_quick_sort<T: Ord>(data: &mut [T]) {
    dual_pivot_quick_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using dual-pivot quicksort.
///
/// Slices shorter than `INSERTION_CUTOFF` are finished with insertion sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::dual_pivot_quick_sort::dual_pivot_quick_sort_by;
///
/// let mut v = vec![3, 8, 1, 6];
/// dual_pivot_quick_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [8, 6, 3, 1]);
/// ```
pub fn dual_pivot_quick_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    dual_pivot_rec(data, &mut compare);
}

const INSERTION_CUTOFF: usize = 27;

/// Recursive worker that shares one comparator across every level of the split.
fn dual_pivot_rec<T, F>(data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    if n < INSERTION_CUTOFF {
        insertion_sort(data, compare);
        return;
    }
    let last = n - 1;
    if compare(&data[0], &data[last]) == Ordering::Greater {
        data.swap(0, last);
    }
    // The two pivots are data[0] (p1, smaller) and data[last] (p2, larger).
    // Invariant: [1..lt] < p1, [lt..k] in [p1, p2), (gt..last) >= p2, [k..=gt] unknown.
    let (mut lt, mut k, mut gt) = (1, 1, last - 1);
    while k <= gt {
        if compare(&data[k], &data[0]) == Ordering::Less {
            data.swap(k, lt);
            lt += 1;
            k += 1;
        } else if compare(&data[k], &data[last]) != Ordering::Less {
            while k < gt && compare(&data[gt], &data[last]) == Ordering::Greater {
                gt -= 1;
            }
            data.swap(k, gt);
            gt -= 1;
            if compare(&data[k], &data[0]) == Ordering::Less {
                data.swap(k, lt);
                lt += 1;
            }
            k += 1;
        } else {
            k += 1;
        }
    }
    // Put both pivots in their final slots.
    data.swap(0, lt - 1);
    data.swap(last, gt + 1);

    let (head, tail) = data.split_at_mut(gt + 1);
    let (less, mid_part) = head.split_at_mut(lt - 1);
    let middle = &mut mid_part[1..];
    let greater = &mut tail[1..];
    dual_pivot_rec(less, compare);
    dual_pivot_rec(middle, compare);
    dual_pivot_rec(greater, compare);
}

/// Plain insertion sort used for small partitions.
fn insertion_sort<T, F>(data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    for i in 1..data.len() {
        let mut j = i;
        while j > 0 && compare(&data[j - 1], &data[j]) == Ordering::Greater {
            data.swap(j - 1, j);
            j -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        dual_pivot_quick_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        dual_pivot_quick_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        dual_pivot_quick_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        dual_pivot_quick_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        dual_pivot_quick_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0xA076_1D64_78BD_642F;
        for len in [2usize, 3, 4, 10, 100, 500] {
            let mut v: Vec<u32> = (0..len)
                .map(|_| {
                    state = state
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    (state >> 33) as u32 % 64
                })
                .collect();
            let mut expected = v.clone();
            expected.sort();
            dual_pivot_quick_sort(&mut v);
            assert_eq!(v, expected, "length {len}");
        }
    }

    #[test]
    fn large_input_with_many_duplicates() {
        let mut v: Vec<u32> = (0..5000).map(|i| (i * 7919) % 10).collect();
        dual_pivot_quick_sort(&mut v);
        assert!(v.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(v.len(), 5000);
    }
}
