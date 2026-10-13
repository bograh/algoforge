//! Strand sort.
//!
//! Repeatedly removes a sorted subsequence ("strand") from the front of the input.
//! Each strand is built in one left-to-right scan: an element joins the strand if it
//! is not smaller than the strand's last element, and otherwise waits for a later
//! strand. The strand is then merged into the accumulated result. Presorted input
//! yields a single strand, so the algorithm is linear there. Random input can need
//! many strands, which makes it quadratic.
//!
//! Strand sort is mostly of historical and teaching interest. It is a natural
//! illustration of how merging sorted lists can be used as the core operation.
//!
//! - Time: O(n^2) worst case, O(n) when the input is already sorted
//! - Space: O(n) for the remaining elements and the result
//! - Stable: no. A later strand can contain an element that equals one taken earlier while being positioned before it in the input

use std::cmp::Ordering;

/// Sorts a slice in ascending order by peeling off sorted strands and merging them.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::strand_sort::strand_sort;
///
/// let mut v = vec![4, 1, 5, 2, 3];
/// strand_sort(&mut v);
/// assert_eq!(v, [1, 2, 3, 4, 5]);
/// ```
pub fn strand_sort<T: Ord + Clone>(data: &mut [T]) {
    strand_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using strand sort.
///
/// Each strand is built in one left-to-right scan, and an already sorted input
/// becomes a single strand, so the merge step does no work at all.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::strand_sort::strand_sort_by;
///
/// let mut v = vec![2, 9, 4];
/// strand_sort_by(&mut v, |a, b| b.cmp(a));
/// assert_eq!(v, [9, 4, 2]);
/// ```
pub fn strand_sort_by<T, F>(data: &mut [T], mut compare: F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let mut remaining: Vec<T> = data.to_vec();
    let mut result: Vec<T> = Vec::with_capacity(data.len());
    while !remaining.is_empty() {
        // Build a strand: take each element that does not go below the strand's last element.
        let mut strand: Vec<T> = Vec::new();
        let mut rest: Vec<T> = Vec::new();
        for x in remaining {
            match strand.last() {
                Some(last) if compare(&x, last) == Ordering::Less => rest.push(x),
                _ => strand.push(x),
            }
        }
        result = merge(&result, &strand, &mut compare);
        remaining = rest;
    }
    data.clone_from_slice(&result);
}

/// Sorts a slice by a key extracted from each element using strand sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::strand_sort::strand_sort_by_key;
///
/// let mut v = vec!["ccc", "a", "bb"];
/// strand_sort_by_key(&mut v, |s| s.len());
/// assert_eq!(v, ["a", "bb", "ccc"]);
/// ```
pub fn strand_sort_by_key<T, K, F>(data: &mut [T], mut key: F)
where
    T: Clone,
    K: Ord,
    F: FnMut(&T) -> K,
{
    strand_sort_by(data, |a, b| key(a).cmp(&key(b)));
}

/// Merges two sorted vectors, preferring `left` on ties.
fn merge<T, F>(left: &[T], right: &[T], compare: &mut F) -> Vec<T>
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let mut out = Vec::with_capacity(left.len() + right.len());
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        if compare(&right[j], &left[i]) == Ordering::Less {
            out.push(right[j].clone());
            j += 1;
        } else {
            out.push(left[i].clone());
            i += 1;
        }
    }
    out.extend_from_slice(&left[i..]);
    out.extend_from_slice(&right[j..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        strand_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![7];
        strand_sort(&mut one);
        assert_eq!(one, [7]);
    }

    #[test]
    fn sorts_unordered_with_duplicates() {
        let mut v = vec![5, 3, 8, 3, 1, 9, 0];
        strand_sort(&mut v);
        assert_eq!(v, [0, 1, 3, 3, 5, 8, 9]);
    }

    #[test]
    fn sorts_reversed() {
        let mut v: Vec<i32> = (0..50).rev().collect();
        strand_sort(&mut v);
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn custom_comparator_descending() {
        let mut v = vec!["pear", "apple", "fig"];
        strand_sort_by(&mut v, |a, b| b.cmp(a));
        assert_eq!(v, ["pear", "fig", "apple"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut state: u64 = 0x082E_FA98_EC4E_6C89;
        let mut v: Vec<u32> = (0..150)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as u32 % 80
            })
            .collect();
        let mut expected = v.clone();
        expected.sort();
        strand_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn sorted_input_forms_one_strand() {
        let mut calls = 0usize;
        let mut v: Vec<u32> = (0..500).collect();
        strand_sort_by(&mut v, |a, b| {
            calls += 1;
            a.cmp(b)
        });
        assert_eq!(v, (0..500).collect::<Vec<_>>());
        // One scan to build the single strand, plus one comparison per merge.
        assert!(calls < 1000, "made {calls} comparisons");
    }

    #[test]
    fn by_key_orders_by_extracted_key() {
        let mut v = vec!["ccc", "a", "bb"];
        strand_sort_by_key(&mut v, |s| s.len());
        assert_eq!(v, ["a", "bb", "ccc"]);
    }
}
