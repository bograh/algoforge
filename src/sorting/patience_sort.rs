//! Patience sort.
//!
//! Elements are dealt one by one onto "piles" like the card game: each element
//! goes on the leftmost pile whose top is greater than it, or starts a new pile
//! on the right. Piles are stacks of strictly decreasing values, so each top is
//! the pile's minimum. The sorted output comes from repeatedly taking the
//! smallest top with a min-heap (a k-way merge of the piles). Ties are broken
//! by original index, which keeps the sort stable.
//!
//! - Time: O(n log n) worst, average and best
//! - Space: O(n)
//! - Stable: yes
//!
//! The number of piles equals the length of the longest non-decreasing
//! subsequence, which [`pile_count`] reports.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Sorts a slice in ascending order using patience sort.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::patience_sort::patience_sort;
///
/// let mut v = vec![4, 1, 3, 2];
/// patience_sort(&mut v);
/// assert_eq!(v, [1, 2, 3, 4]);
/// ```
pub fn patience_sort<T: Ord>(data: &mut [T]) {
    let order = sorted_order(data);
    apply_order(data, &order);
}

/// Returns the number of piles patience sorting creates for `data`.
///
/// This equals the length of the longest non-decreasing subsequence of `data`.
///
/// # Examples
///
/// ```
/// use algoforge::sorting::patience_sort::pile_count;
///
/// assert_eq!(pile_count(&[3, 1, 2]), 2);
/// assert_eq!(pile_count(&[9, 8, 7]), 1);
/// ```
pub fn pile_count<T: Ord>(data: &[T]) -> usize {
    build_piles(data).len()
}

/// Deals the elements into piles. Each pile is a stack of strictly decreasing
/// values whose top is the smallest, and holds indices into `data`.
fn build_piles<T: Ord>(data: &[T]) -> Vec<Vec<usize>> {
    let mut piles: Vec<Vec<usize>> = Vec::new();
    for (i, x) in data.iter().enumerate() {
        // Pile tops increase from left to right, so the leftmost pile whose top
        // is greater than `x` can be found by binary search.
        let p = piles.partition_point(|pile| pile.last().is_some_and(|&top| data[top] <= *x));
        if p == piles.len() {
            piles.push(vec![i]);
        } else {
            piles[p].push(i);
        }
    }
    piles
}

/// Returns the indices of `data` in ascending order of value, ties by index.
fn sorted_order<T: Ord>(data: &[T]) -> Vec<usize> {
    let mut piles = build_piles(data);
    let mut heap = BinaryHeap::with_capacity(piles.len());
    for (p, pile) in piles.iter_mut().enumerate() {
        if let Some(idx) = pile.pop() {
            heap.push(Reverse((&data[idx], idx, p)));
        }
    }
    let mut order = Vec::with_capacity(data.len());
    while let Some(Reverse((_, idx, p))) = heap.pop() {
        order.push(idx);
        if let Some(next) = piles[p].pop() {
            heap.push(Reverse((&data[next], next, p)));
        }
    }
    order
}

/// Rearranges `data` so that position `k` holds the element originally at `order[k]`.
fn apply_order<T>(data: &mut [T], order: &[usize]) {
    // at[i]: current position of the element that started at index i.
    let mut at: Vec<usize> = (0..data.len()).collect();
    // who[p]: original index of the element currently at position p.
    let mut who: Vec<usize> = (0..data.len()).collect();
    for (k, &want) in order.iter().enumerate() {
        let p = at[want];
        if p != k {
            data.swap(k, p);
            let moved = who[k];
            who[p] = moved;
            at[moved] = p;
            who[k] = want;
            at[want] = k;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: &mut u64) -> u64 {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *seed >> 33
    }

    #[test]
    fn sorts_empty_and_single() {
        let mut empty: Vec<i32> = vec![];
        patience_sort(&mut empty);
        assert!(empty.is_empty());
        let mut one = vec![3];
        patience_sort(&mut one);
        assert_eq!(one, [3]);
    }

    #[test]
    fn sorts_with_duplicates() {
        let mut v = vec![4, 1, 3, 1, 4, 2, 2];
        patience_sort(&mut v);
        assert_eq!(v, [1, 1, 2, 2, 3, 4, 4]);
    }

    #[test]
    fn sorts_reversed_and_already_sorted() {
        let mut rev: Vec<i32> = (0..40).rev().collect();
        patience_sort(&mut rev);
        assert_eq!(rev, (0..40).collect::<Vec<_>>());
        let mut sorted: Vec<i32> = (0..40).collect();
        patience_sort(&mut sorted);
        assert_eq!(sorted, (0..40).collect::<Vec<_>>());
    }

    #[test]
    fn sorts_strings() {
        let mut v = vec!["kite", "ant", "owl", "bee", "ant"];
        patience_sort(&mut v);
        assert_eq!(v, ["ant", "ant", "bee", "kite", "owl"]);
    }

    #[test]
    fn matches_std_sort_on_pseudo_random_data() {
        let mut seed = 42;
        let mut v: Vec<u32> = (0..500).map(|_| (lcg(&mut seed) % 100) as u32).collect();
        let mut expected = v.clone();
        expected.sort();
        patience_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn pile_count_matches_longest_non_decreasing() {
        assert_eq!(pile_count::<i32>(&[]), 0);
        assert_eq!(pile_count(&[3, 1, 2]), 2);
        assert_eq!(pile_count(&[5, 1, 2, 3, 4]), 4);
        assert_eq!(pile_count(&[2, 1, 0]), 1);
    }

    #[test]
    fn equal_values_never_share_a_pile() {
        assert_eq!(pile_count(&[1, 1, 1]), 3);
    }
}
