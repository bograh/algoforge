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
