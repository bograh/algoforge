//! Bottom-up merge sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order by merging runs of doubling width.
pub fn bottom_up_merge_sort<T: Ord + Clone>(data: &mut [T]) {
    bottom_up_merge_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using bottom-up merge sort.
pub fn bottom_up_merge_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let mut width = 1;
    while width < n {
        let mut start = 0;
        while start + width < n {
            let mid = start + width;
            let end = mid.saturating_add(width).min(n);
            merge_runs(&mut data[start..end], width, &mut compare);
            start = start.saturating_add(width.saturating_mul(2));
        }
        width = width.saturating_mul(2);
    }
}

/// Merges the sorted runs `run[..mid]` and `run[mid..]` in place.
fn merge_runs<T, F>(run: &mut [T], mid: usize, compare: &mut F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let mut merged = Vec::with_capacity(run.len());
    let (mut left, mut right) = (0, mid);
    while left < mid && right < run.len() {
        // Take from the right run only when it is strictly smaller, keeping the sort stable.
        if compare(&run[right], &run[left]) == Ordering::Less {
            merged.push(run[right].clone());
            right += 1;
        } else {
            merged.push(run[left].clone());
            left += 1;
        }
    }
    merged.extend_from_slice(&run[left..mid]);
    merged.extend_from_slice(&run[right..]);
    run.clone_from_slice(&merged);
}
