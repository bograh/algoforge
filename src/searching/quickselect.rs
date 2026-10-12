//! Quickselect.

use std::cmp::Ordering;

/// Returns the `k`-th smallest element (0-based), reordering `data` in the process.
pub fn quickselect<T: Ord>(data: &mut [T], k: usize) -> Option<&T> {
    if k >= data.len() {
        return None;
    }
    let mut lo = 0;
    let mut hi = data.len() - 1;
    while lo < hi {
        // Move the middle element to the end and use it as the pivot.
        let mid = lo + (hi - lo) / 2;
        data.swap(mid, hi);
        let mut store = lo;
        for i in lo..hi {
            if data[i] < data[hi] {
                data.swap(i, store);
                store += 1;
            }
        }
        data.swap(store, hi);
        match k.cmp(&store) {
            Ordering::Less => hi = store - 1,
            Ordering::Greater => lo = store + 1,
            Ordering::Equal => break,
        }
    }
    Some(&data[k])
}
