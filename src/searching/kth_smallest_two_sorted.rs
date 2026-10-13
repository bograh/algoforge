//! k-th smallest of two sorted slices.
//!
//! Merging two sorted slices would take O(m + n) time. This module instead picks
//! how many of the first `k + 1` elements come from the shorter slice, with a
//! binary search. A split `(i, j)` with `i + j = k + 1` is correct when the largest
//! element taken from each side is no bigger than the smallest element left on the
//! other side. The search finds that split, and the answer is the larger of the two
//! boundary elements.
//!
//! - Time: O(log min(m, n))
//! - Space: O(1)
/// Returns the element of rank `k` (0-based) in the merge of two sorted slices.
///
/// # Examples
///
/// ```
/// use algoforge::searching::kth_smallest_two_sorted::kth_smallest_two_sorted;
///
/// let a = [1, 4, 9];
/// let b = [2, 3, 10, 11];
/// // Merged: 1 2 3 4 9 10 11
/// assert_eq!(kth_smallest_two_sorted(&a, &b, 3), Some(&4));
/// assert_eq!(kth_smallest_two_sorted(&a, &b, 7), None);
/// ```
pub fn kth_smallest_two_sorted<'a, T: Ord>(a: &'a [T], b: &'a [T], k: usize) -> Option<&'a T> {
    let total = a.len() + b.len();
    if k >= total {
        return None;
    }
    // Search the shorter slice; the answer does not depend on which is which.
    let (a, b) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    // Count of the smallest elements we need to place.
    let m = k + 1;
    // i = how many of those m come from `a`; j = m - i come from `b`.
    let mut lo = m.saturating_sub(b.len());
    let mut hi = m.min(a.len());
    while lo < hi {
        let i = lo + (hi - lo) / 2;
        if a[i] < b[m - i - 1] {
            lo = i + 1;
        } else {
            hi = i;
        }
    }
    let i = lo;
    let j = m - i;
    let from_a = if i > 0 { Some(&a[i - 1]) } else { None };
    let from_b = if j > 0 { Some(&b[j - 1]) } else { None };
    from_a.max(from_b)
}

/// Returns the median of the union of two sorted `i64` slices, or `None` if both
/// are empty. For an even total, the two middle values are averaged.
pub fn median_two_sorted(a: &[i64], b: &[i64]) -> Option<f64> {
    let total = a.len() + b.len();
    if total == 0 {
        return None;
    }
    let upper = *kth_smallest_two_sorted(a, b, total / 2)? as f64;
    if total % 2 == 1 {
        return Some(upper);
    }
    let lower = *kth_smallest_two_sorted(a, b, total / 2 - 1)? as f64;
    Some((lower + upper) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Merges two sorted slices and returns the element of rank `k`, by brute force.
    fn brute(a: &[i32], b: &[i32], k: usize) -> Option<i32> {
        let mut all: Vec<i32> = a.iter().chain(b).copied().collect();
        all.sort();
        all.get(k).copied()
    }

    #[test]
    fn matches_brute_force_on_small_pseudo_random_pairs() {
        let mut seed: u64 = 1234;
        let mut next = |bound: u64| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 33) % bound
        };
        for _ in 0..200 {
            let la = next(7) as usize;
            let lb = next(7) as usize;
            let mut a: Vec<i32> = (0..la).map(|_| next(20) as i32).collect();
            let mut b: Vec<i32> = (0..lb).map(|_| next(20) as i32).collect();
            a.sort();
            b.sort();
            for k in 0..la + lb + 1 {
                assert_eq!(
                    kth_smallest_two_sorted(&a, &b, k).copied(),
                    brute(&a, &b, k),
                    "a={a:?} b={b:?} k={k}"
                );
            }
        }
    }

    #[test]
    fn one_side_empty() {
        let a = [1, 4, 9];
        let empty: [i32; 0] = [];
        assert_eq!(kth_smallest_two_sorted(&a, &empty, 1), Some(&4));
        assert_eq!(kth_smallest_two_sorted(&empty, &a, 2), Some(&9));
    }

    #[test]
    fn out_of_range_rank_returns_none() {
        let a = [1, 2];
        let b = [3];
        assert_eq!(kth_smallest_two_sorted(&a, &b, 3), None);
        let empty: [i32; 0] = [];
        assert_eq!(kth_smallest_two_sorted(&empty, &empty, 0), None);
    }

    #[test]
    fn duplicates_across_slices() {
        let a = [2, 2, 2];
        let b = [2, 2];
        for k in 0..5 {
            assert_eq!(kth_smallest_two_sorted(&a, &b, k), Some(&2));
        }
    }
    #[test]
    fn median_of_odd_and_even_totals() {
        assert_eq!(median_two_sorted(&[1, 3], &[2]), Some(2.0));
        let m = median_two_sorted(&[1, 2], &[3, 4]).expect("non-empty");
        assert!((m - 2.5).abs() < 1e-12);
        assert_eq!(median_two_sorted(&[], &[]), None);
    }
}
