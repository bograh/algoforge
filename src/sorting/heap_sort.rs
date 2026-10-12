//! Heap sort.
//!
//! Views the slice as a binary max-heap stored in an array, where the children of
//! index `i` are `2i + 1` and `2i + 2`. The heap is built bottom-up in linear
//! time by sifting down each internal node. The sort then repeatedly swaps the
//! maximum at the root with the last unsorted position and sifts the new root
//! down to restore the heap.
//!
//! Heap sort needs no auxiliary memory and has a guaranteed bound, at the cost
//! of poor cache locality compared with quicksort.
//!
//! - Time: O(n log n) worst, average and best; the build phase is O(n)
//! - Space: O(1)
//! - Stable: no

use std::cmp::Ordering;

/// Sorts a slice in ascending order by building and draining a max-heap.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::heap_sort::heap_sort;
///
/// let mut v = vec![4, 6, 1, 3, 5];
/// heap_sort(&mut v);
/// assert_eq!(v, [1, 3, 4, 5, 6]);
/// ```
pub fn heap_sort<T: Ord>(data: &mut [T]) {
    heap_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using heap sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::heap_sort::heap_sort_by;
///
/// let mut v = vec![2, 9, 4];
/// heap_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [9, 4, 2]);
/// ```
pub fn heap_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    if n < 2 {
        return;
    }
    for start in (0..n / 2).rev() {
        sift_down(data, start, n, &mut compare);
    }
    for end in (1..n).rev() {
        data.swap(0, end);
        sift_down(data, 0, end, &mut compare);
    }
}

/// Sorts a slice by a key extracted from each element using heap sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::heap_sort::heap_sort_by_key;
///
/// let mut v = vec!["bb", "a", "ccc"];
/// heap_sort_by_key(&mut v, |s| std::cmp::Reverse(s.len()));
/// assert_eq!(v, ["ccc", "bb", "a"]);
/// ```
pub fn heap_sort_by_key<T, K, F>(data: &mut [T], mut key: F)
where
    K: Ord,
    F: FnMut(&T) -> K,
{
    heap_sort_by(data, |a, b| key(a).cmp(&key(b)));
}

/// Restores the max-heap property for the subtree rooted at `root`, considering
/// only the first `end` elements.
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
        heap_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        heap_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        heap_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        heap_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        heap_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x5851_F42D_4C95_7F2D;
        let mut v: Vec<u32> = (0..257)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 100
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        heap_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn by_key_orders_by_extracted_key() {
        let mut v = vec![(3, 'c'), (1, 'a'), (2, 'b')];
        heap_sort_by_key(&mut v, |p| std::cmp::Reverse(p.0));
        assert_eq!(v, [(3, 'c'), (2, 'b'), (1, 'a')]);
    }
}
