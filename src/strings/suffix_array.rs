//! Suffix array construction by prefix doubling.
//!
//! A suffix array lists the starting positions of all suffixes in sorted order.
//! The algorithm starts by ranking single characters, then repeatedly doubles
//! the compared length: each suffix is sorted by the pair of ranks covering its
//! first `k` characters and the `k` characters after them. Once every rank is
//! distinct, the order cannot change any further and the loop stops.
//!
//! - Time: O(n log^2 n) with comparison sorting in each doubling round
//! - Space: O(n)
//! - Builds on bytes; `str` callers pass `as_bytes()`

/// Returns the starting indices of all suffixes of `s`, sorted lexicographically.
/// For `"banana"` the result is `[5, 3, 1, 0, 4, 2]`. Empty input gives an empty vector.
///
/// # Examples
///
/// ```
/// use algoforge::strings::suffix_array::suffix_array;
///
/// assert_eq!(suffix_array(b"banana"), [5, 3, 1, 0, 4, 2]);
/// ```
pub fn suffix_array(s: &[u8]) -> Vec<usize> {
    let n = s.len();
    let mut sa: Vec<usize> = (0..n).collect();
    let mut rank: Vec<usize> = s.iter().map(|&b| usize::from(b)).collect();
    let mut next_rank = vec![0; n];
    let mut k = 1;
    while k < n {
        // Sort by the first 2k characters: (rank of i, rank of i + k), where a
        // missing second half sorts before everything else.
        let key = |i: usize| (rank[i], rank.get(i + k).map_or(0, |&r| r + 1));
        sa.sort_by_key(|&i| key(i));

        next_rank[sa[0]] = 0;
        for w in 1..n {
            let bump = usize::from(key(sa[w - 1]) != key(sa[w]));
            next_rank[sa[w]] = next_rank[sa[w - 1]] + bump;
        }
        std::mem::swap(&mut rank, &mut next_rank);
        if rank[sa[n - 1]] == n - 1 {
            break;
        }
        k *= 2;
    }
    sa
}

/// Returns the inverse of a suffix array: `rank[i]` is the position of the
/// suffix starting at `i` within `sa`. `sa` must be a permutation of `0..n`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::suffix_array::{inverse_suffix_array, suffix_array};
///
/// let sa = suffix_array(b"abab");
/// assert_eq!(inverse_suffix_array(&sa), [1, 3, 0, 2]);
/// ```
pub fn inverse_suffix_array(sa: &[usize]) -> Vec<usize> {
    let mut rank = vec![0; sa.len()];
    for (position, &start) in sa.iter().enumerate() {
        rank[start] = position;
    }
    rank
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Quadratic reference: sort the suffixes directly.
    fn naive(s: &[u8]) -> Vec<usize> {
        let mut sa: Vec<usize> = (0..s.len()).collect();
        sa.sort_by(|&a, &b| s[a..].cmp(&s[b..]));
        sa
    }

    #[test]
    fn empty_and_single_byte() {
        assert!(suffix_array(b"").is_empty());
        assert_eq!(suffix_array(b"z"), [0]);
    }

    #[test]
    fn banana_and_mississippi() {
        assert_eq!(suffix_array(b"banana"), [5, 3, 1, 0, 4, 2]);
        assert_eq!(
            suffix_array(b"mississippi"),
            [10, 7, 4, 1, 0, 9, 8, 6, 3, 5, 2]
        );
    }

    #[test]
    fn repeated_characters_order_shorter_first() {
        assert_eq!(suffix_array(b"aaaa"), [3, 2, 1, 0]);
    }

    #[test]
    fn already_sorted_input_is_unchanged_order() {
        assert_eq!(suffix_array(b"abcd"), [0, 1, 2, 3]);
    }

    #[test]
    fn matches_naive_sort_on_pseudo_random_text() {
        let mut state: u64 = 7;
        let text: Vec<u8> = (0..300)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                b"abc"[(state >> 33) as usize % 3]
            })
            .collect();
        assert_eq!(suffix_array(&text), naive(&text));
    }

    #[test]
    fn inverse_maps_suffix_to_position() {
        let sa = suffix_array(b"banana");
        assert_eq!(inverse_suffix_array(&sa), [3, 2, 5, 1, 4, 0]);
        assert!(inverse_suffix_array(&[]).is_empty());
    }
}
