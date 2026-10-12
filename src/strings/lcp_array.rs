//! Longest-common-prefix (LCP) array via Kasai's algorithm.

/// Computes the LCP array of `s` from its suffix array `sa`.
///
/// `lcp[0]` is `0`, and for `i > 0`, `lcp[i]` is the length of the longest common
/// prefix of the suffixes at `sa[i - 1]` and `sa[i]`. Returns `None` when `sa` is
/// not a permutation of `0..s.len()`.
pub fn lcp_array(s: &[u8], sa: &[usize]) -> Option<Vec<usize>> {
    let n = s.len();
    if sa.len() != n {
        return None;
    }
    // rank[i] is the position of suffix i in `sa`; this also validates `sa`.
    let mut rank = vec![usize::MAX; n];
    for (pos, &start) in sa.iter().enumerate() {
        if start >= n || rank[start] != usize::MAX {
            return None;
        }
        rank[start] = pos;
    }

    let mut lcp = vec![0; n];
    // Kasai: the match length drops by at most one when moving to the next suffix.
    let mut h = 0;
    for start in 0..n {
        let pos = rank[start];
        if pos == 0 {
            h = 0;
            continue;
        }
        let prev = sa[pos - 1];
        while start + h < n && prev + h < n && s[start + h] == s[prev + h] {
            h += 1;
        }
        lcp[pos] = h;
        h = h.saturating_sub(1);
    }
    Some(lcp)
}
