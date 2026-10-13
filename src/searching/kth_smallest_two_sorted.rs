//! k-th smallest of two sorted slices.

/// Returns the element of rank `k` (0-based) in the merge of two sorted slices.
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
}
