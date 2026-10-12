//! Longest-common-prefix (LCP) array via Kasai's algorithm.
//!
//! Given a string and its suffix array, the LCP array records how many leading
//! bytes each adjacent pair of sorted suffixes shares. Kasai's observation is
//! that if suffix `i` shares `h` bytes with its predecessor in sorted order, then
//! suffix `i + 1` shares at least `h - 1` bytes with its own predecessor. The
//! running value `h` therefore never needs to restart from zero, except at the
//! first suffix in sorted order.
//!
//! The suffix array is an input; this module does not build it. Invalid arrays
//! (wrong length or not a permutation) return `None`.
//!
//! - Time: O(n) character comparisons overall, given the suffix array
//! - Space: O(n) for the rank and LCP arrays

/// Computes the LCP array of `s` from its suffix array `sa`.
///
/// `lcp[0]` is `0`, and for `i > 0`, `lcp[i]` is the length of the longest common
/// prefix of the suffixes at `sa[i - 1]` and `sa[i]`. Returns `None` when `sa` is
/// not a permutation of `0..s.len()`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::lcp_array::lcp_array;
///
/// // Suffix array of "banana" is [5, 3, 1, 0, 4, 2].
/// let lcp = lcp_array(b"banana", &[5, 3, 1, 0, 4, 2]);
/// assert_eq!(lcp, Some(vec![0, 1, 3, 0, 0, 2]));
/// ```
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

/// Counts the distinct substrings of `s` (the empty string excluded), given its
/// suffix array. Uses `n(n + 1) / 2` total substrings minus the duplicated
/// prefixes recorded in the LCP array. Returns `None` for an invalid `sa`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::lcp_array::count_distinct_substrings;
///
/// assert_eq!(count_distinct_substrings(b"banana", &[5, 3, 1, 0, 4, 2]), Some(15));
/// ```
pub fn count_distinct_substrings(s: &[u8], sa: &[usize]) -> Option<usize> {
    let lcp = lcp_array(s, sa)?;
    let n = s.len();
    let duplicated: usize = lcp.iter().sum();
    Some(n * (n + 1) / 2 - duplicated)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Suffix array by direct sorting, used only to build inputs for the tests.
    fn suffix_array_naive(s: &[u8]) -> Vec<usize> {
        let mut sa: Vec<usize> = (0..s.len()).collect();
        sa.sort_by(|&a, &b| s[a..].cmp(&s[b..]));
        sa
    }

    #[test]
    fn banana_lcp_values() {
        let s = b"banana";
        let sa = suffix_array_naive(s);
        assert_eq!(sa, [5, 3, 1, 0, 4, 2]);
        assert_eq!(lcp_array(s, &sa), Some(vec![0, 1, 3, 0, 0, 2]));
    }

    #[test]
    fn empty_input_gives_empty_array() {
        assert_eq!(lcp_array(b"", &[]), Some(Vec::new()));
    }

    #[test]
    fn repeated_characters_grow_by_one() {
        let s = b"aaaa";
        let sa = suffix_array_naive(s);
        assert_eq!(lcp_array(s, &sa), Some(vec![0, 1, 2, 3]));
    }

    #[test]
    fn rejects_length_mismatch_and_non_permutations() {
        assert_eq!(lcp_array(b"ab", &[0]), None);
        assert_eq!(lcp_array(b"ab", &[0, 0]), None);
        assert_eq!(lcp_array(b"ab", &[0, 2]), None);
    }

    #[test]
    fn matches_direct_comparison_on_pseudo_random_text() {
        let mut state: u64 = 11;
        let s: Vec<u8> = (0..200)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                b"ab"[(state >> 33) as usize % 2]
            })
            .collect();
        let sa = suffix_array_naive(&s);
        let lcp = lcp_array(&s, &sa).unwrap();
        for i in 1..s.len() {
            let (a, b) = (&s[sa[i - 1]..], &s[sa[i]..]);
            let common = a.iter().zip(b).take_while(|(x, y)| x == y).count();
            assert_eq!(lcp[i], common);
        }
    }

    #[test]
    fn counts_distinct_substrings() {
        let banana = b"banana";
        let sa = suffix_array_naive(banana);
        assert_eq!(count_distinct_substrings(banana, &sa), Some(15));
        let aaaa = b"aaaa";
        let sa = suffix_array_naive(aaaa);
        assert_eq!(count_distinct_substrings(aaaa, &sa), Some(4));
        assert_eq!(count_distinct_substrings(b"ab", &[0]), None);
    }
}
