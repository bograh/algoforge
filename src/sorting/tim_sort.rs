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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        tim_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        tim_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        tim_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed_across_runs() {
        let mut v: Vec<i32> = (0..200).rev().collect();
        tim_sort(&mut v);
        assert_eq!(v, (0..200).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        tim_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn is_stable_across_runs() {
        let mut v: Vec<(u32, usize)> = (0..150).map(|i| ((i % 4) as u32, i)).collect();
        tim_sort_by(&mut v, |a, b| a.0.cmp(&b.0));
        assert!(v
            .windows(2)
            .all(|w| w[0].0 < w[1].0 || (w[0].0 == w[1].0 && w[0].1 < w[1].1)));
    }
}
