//! Heap sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order by building and draining a max-heap.
pub fn heap_sort<T: Ord>(data: &mut [T]) {
    heap_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using heap sort.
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
