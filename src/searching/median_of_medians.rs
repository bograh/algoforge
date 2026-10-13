//! Median of medians.
//!
//! A deterministic selection algorithm (Blum, Floyd, Pratt, Rivest and Tarjan).
//! Quickselect with a random or midpoint pivot can degrade to quadratic time. Here
//! the pivot is the median of the medians of groups of five. Half of the groups
//! have a median at most the pivot, and each of those groups contributes at least
//! three elements at most the pivot, so at least about 3/10 of the elements are
//! certainly on one side. The recursion therefore shrinks geometrically.
//!
//! - Time: O(n) worst case
//! - Space: O(n / 5) for the medians buffer, plus O(log n) recursion depth
/// Returns the `k`-th smallest element (0-based), reordering `data` in the process.
///
/// # Examples
///
/// ```
/// use algoforge::searching::median_of_medians::select_kth;
///
/// let mut v = [40, 10, 30, 20, 50];
/// assert_eq!(select_kth(&mut v, 0), Some(10));
/// assert_eq!(select_kth(&mut v, 4), Some(50));
/// ```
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

/// Returns the lower median (rank `(len - 1) / 2`) of `data`, reordering it.
///
/// # Examples
///
/// ```
/// use algoforge::searching::median_of_medians::lower_median;
///
/// let mut v = [7, 3, 5, 1];
/// assert_eq!(lower_median(&mut v), Some(3));
/// ```
pub fn lower_median<T: Ord + Copy>(data: &mut [T]) -> Option<T> {
    if data.is_empty() {
        return None;
    }
    select_kth(data, (data.len() - 1) / 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rank_matches_sorted_order() {
        let original = [13, 2, 8, 21, 5, 1, 34, 3, 9, 0, 11, 7, 4, 6, 10, 12];
        let mut sorted = original;
        sorted.sort();
        for (k, expected) in sorted.iter().enumerate() {
            let mut v = original;
            assert_eq!(select_kth(&mut v, k), Some(*expected), "k = {k}");
        }
    }

    #[test]
    fn out_of_range_rank_returns_none() {
        let mut v = [1, 2, 3];
        assert_eq!(select_kth(&mut v, 3), None);
        let mut empty: Vec<i32> = Vec::new();
        assert_eq!(select_kth(&mut empty, 0), None);
    }

    #[test]
    fn duplicates_are_handled() {
        let mut v = [6, 6, 2, 6, 2, 6, 6, 2, 6, 6];
        assert_eq!(select_kth(&mut v, 0), Some(2));
        let mut v = [6, 6, 2, 6, 2, 6, 6, 2, 6, 6];
        assert_eq!(select_kth(&mut v, 9), Some(6));
    }

    #[test]
    fn matches_sort_on_pseudo_random_data() {
        let mut seed: u64 = 77;
        let original: Vec<u32> = (0..300)
            .map(|_| {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                ((seed >> 33) % 1000) as u32
            })
            .collect();
        let mut sorted = original.clone();
        sorted.sort();
        for k in (0..original.len()).step_by(11) {
            let mut v = original.clone();
            assert_eq!(select_kth(&mut v, k), Some(sorted[k]));
        }
    }
    #[test]
    fn lower_median_of_odd_and_even_lengths() {
        assert_eq!(lower_median(&mut [5, 1, 9]), Some(5));
        assert_eq!(lower_median(&mut [4, 1, 3, 2]), Some(2));
        assert_eq!(lower_median::<i32>(&mut []), None);
    }
}
