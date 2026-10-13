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
