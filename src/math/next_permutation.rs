//! Next lexicographic permutation.
//!
//! Advances a slice to its successor in lexicographic order, in place. The
//! algorithm works in three steps:
//!
//! 1. Find the rightmost *pivot*: the last position `i` with
//!    `items[i] < items[i + 1]`. Everything to its right is in non-increasing
//!    order.
//! 2. Find the rightmost *successor* of the pivot value, which must be greater
//!    than it, and swap the two.
//! 3. Reverse the suffix after the pivot. That suffix was in non-increasing
//!    order, so reversing gives the smallest arrangement for the new prefix.
//!
//! If no pivot exists, the slice is already the largest permutation. Repeated
//! values are handled by the same rules, so each distinct arrangement is
//! produced exactly once.
//!
//! - Time: O(n) per call
//! - Space: O(1)
//!
//! Starting from the sorted slice and calling this repeatedly walks every
//! distinct permutation in order.

/// Rearranges `items` into the next permutation in lexicographic order.
///
/// Returns `false` and leaves the slice unchanged if it is already the last permutation.
///
/// # Examples
///
/// ```
/// use algoforge::math::next_permutation::next_permutation;
///
/// let mut v = [1, 2, 3];
/// assert!(next_permutation(&mut v));
/// assert_eq!(v, [1, 3, 2]);
///
/// let mut last = [3, 2, 1];
/// assert!(!next_permutation(&mut last));
/// ```
pub fn next_permutation<T: Ord>(items: &mut [T]) -> bool {
    let len = items.len();
    if len < 2 {
        return false;
    }
    // Pivot: the rightmost position whose value is smaller than something after it.
    let Some(pivot) = (0..len - 1).rev().find(|&i| items[i] < items[i + 1]) else {
        return false;
    };
    // Successor: the rightmost value greater than the pivot. One exists by the choice of pivot.
    let successor = (pivot + 1..len)
        .rev()
        .find(|&j| items[j] > items[pivot])
        .unwrap_or(pivot + 1);
    items.swap(pivot, successor);
    items[pivot + 1..].reverse();
    true
}

/// Rearranges `items` into the previous permutation in lexicographic order.
///
/// Returns `false` and leaves the slice unchanged if it is already the first permutation.
pub fn prev_permutation<T: Ord>(items: &mut [T]) -> bool {
    let len = items.len();
    if len < 2 {
        return false;
    }
    // Pivot: the rightmost position whose value is larger than something after it.
    let Some(pivot) = (0..len - 1).rev().find(|&i| items[i] > items[i + 1]) else {
        return false;
    };
    // Successor: the rightmost value smaller than the pivot. One exists by the choice of pivot.
    let successor = (pivot + 1..len)
        .rev()
        .find(|&j| items[j] < items[pivot])
        .unwrap_or(pivot + 1);
    items.swap(pivot, successor);
    items[pivot + 1..].reverse();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walks_all_permutations_of_three() {
        let mut v = [1, 2, 3];
        let mut seen = vec![v.to_vec()];
        while next_permutation(&mut v) {
            seen.push(v.to_vec());
        }
        assert_eq!(
            seen,
            [
                vec![1, 2, 3],
                vec![1, 3, 2],
                vec![2, 1, 3],
                vec![2, 3, 1],
                vec![3, 1, 2],
                vec![3, 2, 1],
            ]
        );
    }

    #[test]
    fn previous_is_inverse_of_next() {
        let mut v = [2, 1, 4, 3];
        assert!(next_permutation(&mut v));
        assert!(prev_permutation(&mut v));
        assert_eq!(v, [2, 1, 4, 3]);
    }

    #[test]
    fn first_permutation_has_no_predecessor() {
        let mut v = [1, 2, 3];
        assert!(!prev_permutation(&mut v));
        assert_eq!(v, [1, 2, 3]);
    }

    #[test]
    fn steps_back_from_the_last() {
        let mut v = [3, 2, 1];
        assert!(prev_permutation(&mut v));
        assert_eq!(v, [3, 1, 2]);
    }

    #[test]
    fn last_permutation_is_unchanged() {
        let mut v = [3, 2, 1];
        assert!(!next_permutation(&mut v));
        assert_eq!(v, [3, 2, 1]);
    }

    #[test]
    fn short_slices() {
        let mut empty: [i32; 0] = [];
        assert!(!next_permutation(&mut empty));
        let mut one = [9];
        assert!(!next_permutation(&mut one));
    }

    #[test]
    fn duplicates_produce_each_arrangement_once() {
        let mut v = [1, 1, 2];
        let mut count = 1;
        while next_permutation(&mut v) {
            count += 1;
        }
        assert_eq!(count, 3);
    }
}
