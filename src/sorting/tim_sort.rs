//! Tim sort.
//!
//! The hybrid sort used by Python and Java for objects. Real-world data often
//! contains long already-ordered stretches, so Tim sort first looks for natural
//! runs: non-decreasing stretches are kept and strictly descending ones are
//! reversed. Short runs are extended to `MIN_RUN` elements with stable insertion
//! sort, and the resulting runs are merged in pairs until one run remains. The
//! merge is skipped when two neighbouring runs are already in order.
//!
//! This version merges pairwise rather than maintaining Tim sort's run-stack
//! invariants and galloping mode, so it captures the main benefit (linear time on
//! presorted input) with much less machinery.
//!
//! - Time: O(n log n) worst case; O(n) when the input is already ordered
//! - Space: O(n) for merge buffers
//! - Stable: yes, runs are only reversed when strictly descending and every merge prefers the left run on ties

use std::cmp::Ordering;

/// Minimum length of a run. Shorter natural runs are extended with insertion sort.
const MIN_RUN: usize = 32;

/// Sorts a slice in ascending order with a hybrid of insertion sort and merging.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::tim_sort::tim_sort;
///
/// let mut v = vec![1, 2, 3, 9, 4, 5, 0];
/// tim_sort(&mut v);
/// assert_eq!(v, [0, 1, 2, 3, 4, 5, 9]);
/// ```
pub fn tim_sort<T: Ord + Clone>(data: &mut [T]) {
    tim_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using Tim sort.
///
/// Natural runs are detected first: a non-decreasing run is kept as is, and a
/// strictly descending run is reversed. Runs shorter than `MIN_RUN` are extended
/// with insertion sort. The runs are then merged pairwise until one remains.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::tim_sort::tim_sort_by;
///
/// let mut v = vec![3, 1, 2];
/// tim_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [3, 2, 1]);
/// ```
pub fn tim_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut lo = 0;
    while lo < n {
        let mut hi = (lo + 1).min(n);
        if hi < n {
            if compare(&data[hi], &data[lo]) == Ordering::Less {
                // Strictly descending: extend, then reverse. Reversal keeps the order stable
                // because no two elements in the run are equal.
                while hi + 1 < n && compare(&data[hi + 1], &data[hi]) == Ordering::Less {
                    hi += 1;
                }
                hi += 1;
                data[lo..hi].reverse();
            } else {
                while hi + 1 < n && compare(&data[hi + 1], &data[hi]) != Ordering::Less {
                    hi += 1;
                }
                hi += 1;
            }
        }
        let target = (lo + MIN_RUN).min(n);
        if hi < target {
            insertion_sort(&mut data[lo..target], &mut compare);
            hi = target;
        }
        runs.push((lo, hi));
        lo = hi;
    }

    while runs.len() > 1 {
        let mut next = Vec::with_capacity(runs.len() / 2 + 1);
        for pair in runs.chunks(2) {
            match pair {
                [(a_lo, a_hi), (_, b_hi)] => {
                    merge_runs(&mut data[*a_lo..*b_hi], a_hi - a_lo, &mut compare);
                    next.push((*a_lo, *b_hi));
                }
                [single] => next.push(*single),
                _ => {}
            }
        }
        runs = next;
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
/// The merge is skipped when the two runs are already in order.
fn merge_runs<T, F>(run: &mut [T], mid: usize, compare: &mut F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    if mid == 0 || mid >= run.len() || compare(&run[mid], &run[mid - 1]) != Ordering::Less {
        return;
    }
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

    #[test]
    fn sorted_input_is_a_single_natural_run() {
        let mut calls = 0usize;
        let mut v: Vec<u32> = (0..1000).collect();
        tim_sort_by(&mut v, |a, b| {
            calls += 1;
            a.cmp(b)
        });
        assert_eq!(v, (0..1000).collect::<Vec<_>>());
        assert!(calls < 2000, "made {calls} comparisons");
    }
}
