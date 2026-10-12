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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rank_matches_sorted_order() {
        let original = [9, 1, 8, 2, 7, 3, 6, 4, 5, 0];
        let mut sorted = original;
        sorted.sort();
        for (k, expected) in sorted.iter().enumerate() {
            let mut v = original;
            assert_eq!(quickselect(&mut v, k).copied(), Some(*expected), "k = {k}");
        }
    }

    #[test]
    fn out_of_range_rank_returns_none() {
        let mut v = [1, 2, 3];
        assert_eq!(quickselect(&mut v, 3), None);
        let mut empty: Vec<i32> = Vec::new();
        assert_eq!(quickselect(&mut empty, 0), None);
    }

    #[test]
    fn duplicates_are_handled() {
        let mut v = [4, 4, 1, 4, 1, 4];
        assert_eq!(quickselect(&mut v, 0).copied(), Some(1));
        let mut v = [4, 4, 1, 4, 1, 4];
        assert_eq!(quickselect(&mut v, 5).copied(), Some(4));
    }

    #[test]
    fn matches_sort_on_pseudo_random_data() {
        let mut seed: u64 = 5;
        let original: Vec<u32> = (0..120)
            .map(|_| {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                ((seed >> 33) % 50) as u32
            })
            .collect();
        let mut sorted = original.clone();
        sorted.sort();
        for k in (0..original.len()).step_by(7) {
            let mut v = original.clone();
            assert_eq!(quickselect(&mut v, k).copied(), Some(sorted[k]));
        }
    }
}
