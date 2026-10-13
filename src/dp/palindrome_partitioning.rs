//! Palindrome partitioning.
//!
//! Splits a sequence into the fewest contiguous palindromic pieces. A table of
//! palindrome flags is filled by increasing span length, then a second pass
//! finds the minimum number of pieces for every prefix. Items only need
//! `PartialEq`, so the same code handles bytes, characters or numbers.
//!
//! - Time: O(n^2) for the table and the prefix pass
//! - Space: O(n^2) for the palindrome table
//! - Partition: one optimal split is recovered by walking back from the end

/// Builds the palindrome table and the fewest-pieces table for `seq`.
///
/// `best[k]` is the fewest palindromic pieces covering the prefix of length `k`.
fn tables<T: PartialEq>(seq: &[T]) -> (Vec<Vec<bool>>, Vec<usize>) {
    let n = seq.len();
    // A single item is always a palindrome, even when `T` is not reflexive (NaN).
    let mut palindrome = vec![vec![false; n]; n];
    for len in 1..=n {
        for i in 0..=n - len {
            let j = i + len - 1;
            palindrome[i][j] =
                len == 1 || (seq[i] == seq[j] && (len == 2 || palindrome[i + 1][j - 1]));
        }
    }
    let mut best = vec![usize::MAX; n + 1];
    best[0] = 0;
    for end in 1..=n {
        for start in 0..end {
            if palindrome[start][end - 1] {
                best[end] = best[end].min(best[start] + 1);
            }
        }
    }
    (palindrome, best)
}

/// Returns the minimum number of cuts needed to split `seq` into palindromic pieces.
///
/// # Examples
///
/// ```
/// use algoforge::dp::palindrome_partitioning::min_cuts;
///
/// assert_eq!(min_cuts(b"aab"), 1);
/// assert_eq!(min_cuts(b"racecar"), 0);
/// ```
pub fn min_cuts<T: PartialEq>(seq: &[T]) -> usize {
    let (_, best) = tables(seq);
    best[seq.len()].saturating_sub(1)
}

/// Returns one split of `seq` into the fewest possible palindromic pieces.
///
/// Concatenating the returned pieces gives back `seq`.
///
/// # Examples
///
/// ```
/// use algoforge::dp::palindrome_partitioning::min_partition;
///
/// let parts = min_partition(b"aab");
/// assert_eq!(parts, vec![b"aa".to_vec(), b"b".to_vec()]);
/// ```
pub fn min_partition<T: PartialEq + Clone>(seq: &[T]) -> Vec<Vec<T>> {
    let (palindrome, best) = tables(seq);
    let mut pieces = Vec::new();
    let mut end = seq.len();
    while end > 0 {
        // Walk backwards, picking any palindromic piece that lies on an optimal path.
        let start = (0..end)
            .find(|&s| palindrome[s][end - 1] && best[s] + 1 == best[end])
            .unwrap_or(end - 1);
        pieces.push(seq[start..end].to_vec());
        end = start;
    }
    pieces.reverse();
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_single_need_no_cuts() {
        assert_eq!(min_cuts::<u8>(&[]), 0);
        assert_eq!(min_cuts(b"x"), 0);
    }

    #[test]
    fn whole_input_palindrome_needs_no_cuts() {
        assert_eq!(min_cuts(b"racecar"), 0);
        assert_eq!(min_cuts(b"abba"), 0);
    }

    #[test]
    fn classic_examples() {
        assert_eq!(min_cuts(b"aab"), 1);
        assert_eq!(min_cuts(b"abccbc"), 2);
    }

    #[test]
    fn all_distinct_needs_one_cut_per_gap() {
        assert_eq!(min_cuts(b"abcd"), 3);
    }

    #[test]
    fn works_on_any_comparable_items() {
        assert_eq!(min_cuts(&[1, 2, 1, 3, 3, 1]), 2);
    }

    #[test]
    fn partition_uses_min_cuts_plus_one_palindromes() {
        let seq = b"abccbc";
        let parts = min_partition(seq);
        assert_eq!(parts.len(), min_cuts(seq) + 1);
        assert_eq!(parts.concat(), seq.to_vec());
        for part in &parts {
            assert!(part.iter().eq(part.iter().rev()));
        }
    }
}
