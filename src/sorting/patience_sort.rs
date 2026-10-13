//! Patience sort.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Sorts a slice in ascending order using patience sort.
pub fn patience_sort<T: Ord>(data: &mut [T]) {
    let order = sorted_order(data);
    apply_order(data, &order);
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
