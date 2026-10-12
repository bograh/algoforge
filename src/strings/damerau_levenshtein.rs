//! Damerau-Levenshtein edit distance.
//!
//! Extends Levenshtein with one more operation: swapping two adjacent elements
//! costs a single edit, which matches how people make typos.
//!
//! Two variants are provided:
//!
//! - [`distance`] is the optimal string alignment (restricted) form. It runs a
//!   plain dynamic program and never edits a substring twice, so it is simple
//!   but can overestimate some distances.
//! - [`unrestricted_distance`] is the true metric. It follows Lowrance and
//!   Wagner and tracks, for each element, the last row where it appeared in `a`.
//!
//! - Time: O(n * m) for `distance`; O(n * m) expected for `unrestricted_distance`
//!   with hashing, plus the cost of hashing each element
//! - Space: O(n * m) for the full table in both variants

use std::collections::HashMap;
use std::hash::Hash;

/// Returns the minimum number of insertions, deletions, substitutions and
/// adjacent transpositions needed to turn `a` into `b`. Each substring may be
/// edited at most once, so `"ca"` to `"abc"` costs 3.
///
/// # Examples
///
/// ```
/// use algoforge::strings::damerau_levenshtein::distance;
///
/// assert_eq!(distance(b"receive", b"recieve"), 1);
/// ```
pub fn distance<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    let (n, m) = (a.len(), b.len());
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let substitution = d[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
            let mut best = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(substitution);
            // Adjacent transposition: "ab" -> "ba" costs one edit.
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = best;
        }
    }
    d[n][m]
}

/// Returns the unrestricted Damerau-Levenshtein distance, where a substring may
/// be edited again after a transposition. `"ca"` to `"abc"` costs 2 here (swap
/// to `"ac"`, then insert `b`), while [`distance`] gives 3.
///
/// # Examples
///
/// ```
/// use algoforge::strings::damerau_levenshtein::unrestricted_distance;
///
/// assert_eq!(unrestricted_distance(b"ca", b"abc"), 2);
/// ```
///
/// Uses the Lowrance-Wagner algorithm, remembering the last row where each
/// element of `a` occurred.
pub fn unrestricted_distance<T: Hash + Eq>(a: &[T], b: &[T]) -> usize {
    let (n, m) = (a.len(), b.len());
    let max_dist = n + m;
    // d has a sentinel row and column at index 0 holding `max_dist`.
    let mut d = vec![vec![0usize; m + 2]; n + 2];
    d[0][0] = max_dist;
    for i in 0..=n {
        d[i + 1][0] = max_dist;
        d[i + 1][1] = i;
    }
    for j in 0..=m {
        d[0][j + 1] = max_dist;
        d[1][j + 1] = j;
    }

    let mut last_row: HashMap<&T, usize> = HashMap::new();
    for i in 1..=n {
        let mut last_match_col = 0;
        for j in 1..=m {
            let last_i = last_row.get(&b[j - 1]).copied().unwrap_or(0);
            let last_j = last_match_col;
            let cost = if a[i - 1] == b[j - 1] {
                last_match_col = j;
                0
            } else {
                1
            };
            let transposition = d[last_i][last_j] + (i - last_i - 1) + 1 + (j - last_j - 1);
            d[i + 1][j + 1] = (d[i][j] + cost)
                .min(d[i + 1][j] + 1)
                .min(d[i][j + 1] + 1)
                .min(transposition);
        }
        last_row.insert(&a[i - 1], i);
    }
    d[n + 1][m + 1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_swap_costs_one() {
        assert_eq!(distance(b"ab", b"ba"), 1);
        assert_eq!(distance(b"abcd", b"acbd"), 1);
    }

    #[test]
    fn plain_levenshtein_cases_still_hold() {
        assert_eq!(distance(b"kitten", b"sitting"), 3);
        assert_eq!(distance(b"flaw", b"lawn"), 2);
    }

    #[test]
    fn empty_and_identical_inputs() {
        assert_eq!(distance::<u8>(&[], &[]), 0);
        assert_eq!(distance(b"", b"xyz"), 3);
        assert_eq!(distance(b"same", b"same"), 0);
    }

    #[test]
    fn typo_examples() {
        assert_eq!(distance(b"receive", b"recieve"), 1);
        assert_eq!(distance(b"teh", b"the"), 1);
    }

    #[test]
    fn generic_elements() {
        assert_eq!(distance(&[1, 2, 3, 4], &[2, 1, 3, 4]), 1);
    }

    #[test]
    fn unrestricted_allows_edits_after_transposition() {
        assert_eq!(distance(b"ca", b"abc"), 3);
        assert_eq!(unrestricted_distance(b"ca", b"abc"), 2);
    }

    #[test]
    fn unrestricted_agrees_on_simple_cases() {
        assert_eq!(unrestricted_distance(b"ab", b"ba"), 1);
        assert_eq!(unrestricted_distance(b"kitten", b"sitting"), 3);
        assert_eq!(unrestricted_distance::<u8>(&[], &[]), 0);
    }
}
