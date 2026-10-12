//! Binary insertion sort.
//!
//! A variant of insertion sort that finds where each element belongs with a
//! binary search over the sorted prefix, then shifts the block in one rotation.
//! The search needs only O(log n) comparisons per element, but moving elements
//! still costs O(n) per insertion, so the overall running time stays quadratic.
//!
//! - Time: O(n log n) comparisons, O(n^2) element moves in the worst case
//! - Space: O(1)
//! - Stable: yes, the insertion point is placed after every equal element

use std::cmp::Ordering;

/// Sorts a slice in ascending order, finding each insertion point by binary search.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::binary_insertion_sort::binary_insertion_sort;
///
/// let mut v = vec![4, 1, 3, 2];
/// binary_insertion_sort(&mut v);
/// assert_eq!(v, [1, 2, 3, 4]);
/// ```
pub fn binary_insertion_sort<T: Ord>(data: &mut [T]) {
    binary_insertion_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using binary insertion sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::binary_insertion_sort::binary_insertion_sort_by;
///
/// let mut v = vec![1, 5, 2];
/// binary_insertion_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [5, 2, 1]);
/// ```
pub fn binary_insertion_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    for i in 1..data.len() {
        let insert_at = partition_point(&data[..i], &data[i], &mut compare);
        data[insert_at..=i].rotate_right(1);
    }
}

/// Returns the number of leading elements of `sorted` that are `<= key`.
///
/// `sorted` must already be ordered by `compare`; otherwise the result is unspecified
/// but still within bounds.
fn partition_point<T, F>(sorted: &[T], key: &T, compare: &mut F) -> usize
where
    F: FnMut(&T, &T) -> Ordering,
{
    sorted.partition_point(|x| compare(x, key) != Ordering::Greater)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        binary_insertion_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        binary_insertion_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        binary_insertion_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        binary_insertion_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        binary_insertion_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn is_stable() {
        let mut v = vec![(2, "a"), (1, "b"), (2, "c"), (1, "d")];
        binary_insertion_sort_by(&mut v, |x, y| x.0.cmp(&y.0));
        assert_eq!(v, [(1, "b"), (1, "d"), (2, "a"), (2, "c")]);
    }

    #[test]
    fn uses_fewer_comparisons_than_linear_insertion() {
        let mut calls = 0usize;
        let mut v: Vec<u32> = (0..64).rev().collect();
        binary_insertion_sort_by(&mut v, |a, b| {
            calls += 1;
            a.cmp(b)
        });
        assert_eq!(v, (0..64).collect::<Vec<_>>());
        // Linear insertion of a reversed input needs ~n^2/2 = 2016 comparisons.
        assert!(calls < 1000, "made {calls} comparisons");
    }
}
