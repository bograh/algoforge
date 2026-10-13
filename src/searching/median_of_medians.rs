//! Median of medians.

/// Returns the `k`-th smallest element (0-based), reordering `data` in the process.
pub fn select_kth<T: Ord + Copy>(data: &mut [T], k: usize) -> Option<T> {
    if k >= data.len() {
        return None;
    }
    Some(select(data, k))
}

/// Recursive selection with a median-of-medians pivot. Requires `k < data.len()`.
fn select<T: Ord + Copy>(data: &mut [T], k: usize) -> T {
    if data.len() <= 5 {
        data.sort_unstable();
        return data[k];
    }
    // The median of each group of five, gathered in a separate buffer.
    let mut medians: Vec<T> = data
        .chunks_mut(5)
        .map(|chunk| {
            chunk.sort_unstable();
            chunk[chunk.len() / 2]
        })
        .collect();
    let mid = medians.len() / 2;
    let pivot = select(&mut medians, mid);

    // Split into below-pivot, equal-to-pivot and above-pivot regions.
    let lt = partition(data, |x| *x < pivot);
    if k < lt {
        return select(&mut data[..lt], k);
    }
    let le = lt + partition(&mut data[lt..], |x| *x <= pivot);
    if k < le {
        return pivot;
    }
    select(&mut data[le..], k - le)
}

/// Moves every element that satisfies `keep` to the front and returns how many did.
fn partition<T>(data: &mut [T], keep: impl Fn(&T) -> bool) -> usize {
    let mut store = 0;
    for i in 0..data.len() {
        if keep(&data[i]) {
            data.swap(store, i);
            store += 1;
        }
    }
    store
}
