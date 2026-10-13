//! Introspective sort.
//!
//! Introsort, introduced by David Musser, is the algorithm behind many standard
//! library `sort_unstable` implementations. It runs quicksort, which is fast on
//! average, while counting recursion depth. If the depth exceeds about 2 log2(n),
//! which only happens on unlucky or adversarial inputs, the current partition is
//! finished with heap sort. Small partitions are finished with insertion sort,
//! which is faster than recursing at that size.
//!
//! The result combines quicksort's typical speed with heap sort's O(n log n)
//! guarantee.
//!
//! - Time: O(n log n) worst case, O(n log n) average
//! - Space: O(log n) stack
//! - Stable: no

use std::cmp::Ordering;

/// Sorts a slice in ascending order with introsort: quicksort that falls back to heap sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::intro_sort::intro_sort;
///
/// let mut v = vec![9, 4, 6, 2, 8];
/// intro_sort(&mut v);
/// assert_eq!(v, [2, 4, 6, 8, 9]);
/// ```
pub fn intro_sort<T: Ord>(data: &mut [T]) {
    intro_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using introsort.
///
/// Recursion depth is limited to about `2 * log2(n)`. When the limit runs out on a
/// partition, that partition is sorted with heap sort, so the worst case stays
/// O(n log n) instead of quicksort's O(n^2).
///
/// # Examples
///
/// ```
/// use algoforge::sorting::intro_sort::intro_sort_by;
///
/// let mut v = vec![1, 7, 3];
/// intro_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [7, 3, 1]);
/// ```
pub fn intro_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let depth = 2 * (usize::BITS - data.len().leading_zeros()) as usize;
    sort_rec(data, depth, &mut compare);
}

/// Slices at or below this length are finished with insertion sort.
const INSERTION_CUTOFF: usize = 16;

/// Quicksort with an insertion sort cutoff and a heap sort fallback on depth exhaustion.
fn sort_rec<T, F>(mut data: &mut [T], mut depth: usize, compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    while data.len() > INSERTION_CUTOFF {
        if depth == 0 {
            heap_sort(data, compare);
            return;
        }
        depth -= 1;
        let p = partition(data, compare);
        let (left, right) = data.split_at_mut(p);
        sort_rec(left, depth, compare);
        data = &mut right[1..];
    }
    insertion_sort(data, compare);
}

/// Lomuto partition with the median of first, middle and last as pivot.
fn partition<T, F>(data: &mut [T], compare: &mut F) -> usize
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
    data.swap(mid, last);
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

/// Insertion sort for short slices.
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

/// Heap sort used as the fallback when quicksort recurses too deeply.
fn heap_sort<T, F>(data: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    for start in (0..n / 2).rev() {
        sift_down(data, start, n, compare);
    }
    for end in (1..n).rev() {
        data.swap(0, end);
        sift_down(data, 0, end, compare);
    }
}

/// Restores the max-heap property for the subtree rooted at `root` within the first `end` elements.
fn sift_down<T, F>(data: &mut [T], mut root: usize, end: usize, compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    loop {
        let mut child = 2 * root + 1;
        if child >= end {
            break;
        }
        if child + 1 < end && compare(&data[child], &data[child + 1]) == Ordering::Less {
            child += 1;
        }
        if compare(&data[root], &data[child]) != Ordering::Less {
            break;
        }
        data.swap(root, child);
        root = child;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        intro_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        intro_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        intro_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..200).rev().collect();
        intro_sort(&mut v);
        assert_eq!(v, (0..200).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        intro_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0xA409_3822_299F_31D0;
        let mut v: Vec<u32> = (0..400)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 300
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        intro_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn heap_fallback_handles_adversarial_depth() {
        // Many equal keys make naive quicksort degrade; the depth limit must still terminate quickly.
        let mut v: Vec<u32> = (0..3000).map(|i| (i % 2) as u32).collect();
        intro_sort(&mut v);
        assert!(v.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(v.iter().filter(|&&x| x == 1).count(), 1500);
    }
}
