//! Merge sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order using top-down merge sort.
pub fn merge_sort<T: Ord + Clone>(data: &mut [T]) {
    merge_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using top-down merge sort.
pub fn merge_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    merge_sort_rec(data, &mut compare);
}

/// Recursive worker that shares one comparator across every level of the split.
fn merge_sort_rec<T, F>(data: &mut [T], compare: &mut F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let n = data.len();
    if n < 2 {
        return;
    }
    let mid = n / 2;
    merge_sort_rec(&mut data[..mid], compare);
    merge_sort_rec(&mut data[mid..], compare);

    let mut merged = Vec::with_capacity(n);
    let (mut left, mut right) = (0, mid);
    while left < mid && right < n {
        // Take from the right only when it is strictly smaller, which keeps the sort stable.
        if compare(&data[right], &data[left]) == Ordering::Less {
            merged.push(data[right].clone());
            right += 1;
        } else {
            merged.push(data[left].clone());
            left += 1;
        }
    }
    merged.extend_from_slice(&data[left..mid]);
    merged.extend_from_slice(&data[right..]);
    data.clone_from_slice(&merged);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        merge_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        merge_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        merge_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        merge_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        merge_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn is_stable() {
        let mut v = vec![(2, "a"), (1, "b"), (2, "c"), (1, "d")];
        merge_sort_by(&mut v, |x, y| x.0.cmp(&y.0));
        assert_eq!(v, [(1, "b"), (1, "d"), (2, "a"), (2, "c")]);
    }
}
