//! Palindrome partitioning.

/// Returns the minimum number of cuts needed to split `seq` into palindromic pieces.
pub fn min_cuts<T: PartialEq>(seq: &[T]) -> usize {
    let n = seq.len();
    // palindrome[i][j] is true when seq[i..=j] reads the same in both directions.
    let mut palindrome = vec![vec![false; n]; n];
    for len in 1..=n {
        for i in 0..=n - len {
            let j = i + len - 1;
            palindrome[i][j] =
                len == 1 || (seq[i] == seq[j] && (len == 2 || palindrome[i + 1][j - 1]));
        }
    }
    // best[k] is the fewest palindromic pieces covering the prefix of length k.
    let mut best = vec![usize::MAX; n + 1];
    best[0] = 0;
    for end in 1..=n {
        for start in 0..end {
            if palindrome[start][end - 1] {
                best[end] = best[end].min(best[start] + 1);
            }
        }
    }
    best[n].saturating_sub(1)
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
}
