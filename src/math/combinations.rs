//! All k-element combinations of a slice.

fn collect<T: Clone>(
    items: &[T],
    k: usize,
    start: usize,
    current: &mut Vec<T>,
    out: &mut Vec<Vec<T>>,
) {
    if current.len() == k {
        out.push(current.clone());
        return;
    }
    for (i, item) in items.iter().enumerate().skip(start) {
        current.push(item.clone());
        collect(items, k, i + 1, current, out);
        current.pop();
    }
}

/// Returns every `k`-element subset of `items`, preserving input order within each subset.
///
/// Results are in lexicographic order of positions. `k == 0` yields one empty
/// combination, and `k > items.len()` yields none.
pub fn combinations<T: Clone>(items: &[T], k: usize) -> Vec<Vec<T>> {
    let mut out = Vec::new();
    let mut current = Vec::with_capacity(k);
    collect(items, k, 0, &mut current, &mut out);
    out
}
