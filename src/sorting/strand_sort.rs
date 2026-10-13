//! Strand sort.

use std::cmp::Ordering;

/// Sorts a slice in ascending order by peeling off sorted strands and merging them.
pub fn strand_sort<T: Ord + Clone>(data: &mut [T]) {
    strand_sort_by(data, |a, b| a.cmp(b));
}

/// Sorts a slice with a custom comparator using strand sort.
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
