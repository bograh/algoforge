//! Longest-common-prefix (LCP) array via Kasai's algorithm.

/// Computes the LCP array of `s` from its suffix array `sa`.
///
/// `lcp[0]` is `0`, and for `i > 0`, `lcp[i]` is the length of the longest common
/// prefix of the suffixes at `sa[i - 1]` and `sa[i]`. Returns `None` when `sa` is
/// not a permutation of `0..s.len()`.
pub fn lcp_array(_s: &[u8], _sa: &[usize]) -> Option<Vec<usize>> {
    todo!()
}
