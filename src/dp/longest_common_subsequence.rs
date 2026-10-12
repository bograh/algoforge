//! Longest common subsequence.
//!
//! A subsequence keeps the order of elements but may skip positions. The
//! longest common subsequence (LCS) of two sequences is the longest one that is
//! a subsequence of both.
//!
//! Let `table[i][j]` be the LCS length of the prefixes `a[..i]` and `b[..j]`.
//! If `a[i-1] == b[j-1]`, that character extends the LCS of the shorter
//! prefixes; otherwise the answer is the larger of dropping one character from
//! either side. [`longest_common_subsequence`] walks the full table back from
//! the corner to recover one optimal sequence. [`lcs_length`] only needs the
//! previous row of the table, so it runs in memory proportional to the shorter
//! input.
//!
//! - Time: O(n * m)
//! - Space: O(n * m) for the traceback, O(min(n, m)) for [`lcs_length`]

/// Returns the length of the longest subsequence common to `a` and `b`.
///
/// Uses two rows of the table, sized by the shorter input.
///
/// # Examples
///
/// ```
/// use algoforge::dp::longest_common_subsequence::lcs_length;
///
/// assert_eq!(lcs_length(&"AGGTAB".chars().collect::<Vec<_>>(), &"GXTXAYB".chars().collect::<Vec<_>>()), 4);
/// ```
pub fn lcs_length<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let mut prev = vec![0usize; short.len() + 1];
    let mut curr = vec![0usize; short.len() + 1];
    for x in long {
        for (j, y) in short.iter().enumerate() {
            curr[j + 1] = if x == y {
                prev[j] + 1
            } else {
                prev[j + 1].max(curr[j])
            };
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[short.len()]
}

/// Builds the table where `table[i][j]` is the LCS length of `a[..i]` and `b[..j]`.
fn lcs_table<T: PartialEq>(a: &[T], b: &[T]) -> Vec<Vec<usize>> {
    let mut table = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            table[i][j] = if a[i - 1] == b[j - 1] {
                table[i - 1][j - 1] + 1
            } else {
                table[i - 1][j].max(table[i][j - 1])
            };
        }
    }
    table
}

/// Returns one longest subsequence common to `a` and `b`.
///
/// # Examples
///
/// ```
/// use algoforge::dp::longest_common_subsequence::longest_common_subsequence;
///
/// let a: Vec<char> = "ABCBDAB".chars().collect();
/// let b: Vec<char> = "BDCABA".chars().collect();
/// assert_eq!(longest_common_subsequence(&a, &b).len(), 4);
/// ```
pub fn longest_common_subsequence<T: PartialEq + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let table = lcs_table(a, b);
    let (mut i, mut j) = (a.len(), b.len());
    let mut out = Vec::with_capacity(table[i][j]);
    while i > 0 && j > 0 {
        if a[i - 1] == b[j - 1] {
            out.push(a[i - 1].clone());
            i -= 1;
            j -= 1;
        } else if table[i - 1][j] >= table[i][j - 1] {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    out.reverse();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    fn is_subsequence<T: PartialEq>(sub: &[T], seq: &[T]) -> bool {
        let mut rest = seq.iter();
        sub.iter().all(|s| rest.any(|x| x == s))
    }

    #[test]
    fn empty_inputs_have_no_common_subsequence() {
        let empty: [char; 0] = [];
        assert_eq!(lcs_length(&empty, &chars("abc")), 0);
        assert!(longest_common_subsequence(&chars("abc"), &empty).is_empty());
    }

    #[test]
    fn identical_sequences_are_their_own_lcs() {
        let s = chars("abcde");
        assert_eq!(lcs_length(&s, &s), 5);
        assert_eq!(longest_common_subsequence(&s, &s), s);
    }

    #[test]
    fn disjoint_sequences_have_no_common_elements() {
        assert_eq!(lcs_length(&chars("abc"), &chars("xyz")), 0);
        assert!(longest_common_subsequence(&chars("abc"), &chars("xyz")).is_empty());
    }

    #[test]
    fn classic_pair_has_length_four() {
        let a = chars("ABCBDAB");
        let b = chars("BDCABA");
        assert_eq!(lcs_length(&a, &b), 4);

        let lcs = longest_common_subsequence(&a, &b);
        assert_eq!(lcs.len(), 4);
        assert!(is_subsequence(&lcs, &a));
        assert!(is_subsequence(&lcs, &b));
    }

    #[test]
    fn works_on_non_char_types() {
        let a = [1, 3, 4, 1, 2, 1, 3];
        let b = [3, 4, 1, 2, 1, 3, 3];
        assert_eq!(longest_common_subsequence(&a, &b), [3, 4, 1, 2, 1, 3]);
    }

    #[test]
    fn length_is_symmetric_and_matches_traceback() {
        let a = chars("AGGTAB");
        let b = chars("GXTXAYB");
        assert_eq!(lcs_length(&a, &b), 4);
        assert_eq!(lcs_length(&b, &a), 4);
        assert_eq!(lcs_length(&a, &b), longest_common_subsequence(&a, &b).len());
    }
}
