//! Tim sort.

use std::cmp::Ordering;

/// Length of the fixed runs that are sorted with insertion sort before merging.
const MIN_RUN: usize = 32;

/// Sorts a slice in ascending order with a hybrid of insertion sort and merging.
pub fn tim_sort<T: Ord + Clone>(data: &mut [T]) {
    tim_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using Tim sort.
pub fn tim_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    for start in (0..n).step_by(MIN_RUN) {
        let end = (start + MIN_RUN).min(n);
        insertion_sort(&mut data[start..end], &mut compare);
    }
    let mut width = MIN_RUN;
    while width < n {
        let mut lo = 0;
        while lo + width < n {
            let hi = (lo + 2 * width).min(n);
            merge_runs(&mut data[lo..hi], width, &mut compare);
            lo = hi;
        }
        width *= 2;
    }
}

/// Stable insertion sort for one run.
fn insertion_sort<T, F>(run: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    for i in 1..run.len() {
        let mut j = i;
        while j > 0 && compare(&run[j - 1], &run[j]) == Ordering::Greater {
            run.swap(j - 1, j);
            j -= 1;
        }
    }
}

/// Merges the sorted runs `run[..mid]` and `run[mid..]` in place, stably.
fn merge_runs<T, F>(run: &mut [T], mid: usize, compare: &mut F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let mut merged = Vec::with_capacity(run.len());
    let (mut left, mut right) = (0, mid);
    while left < mid && right < run.len() {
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
