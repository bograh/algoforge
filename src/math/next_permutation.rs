//! Next lexicographic permutation.

/// Rearranges `items` into the next permutation in lexicographic order.
///
/// Returns `false` and leaves the slice unchanged if it is already the last permutation.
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
