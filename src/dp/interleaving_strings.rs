//! Interleaving strings.

/// Returns `true` if `c` can be formed by interleaving `a` and `b`, keeping the order of each.
pub fn is_interleave(a: &str, b: &str, c: &str) -> bool {
    if a.len() + b.len() != c.len() {
        return false;
    }
    // The result is symmetric in a and b, so keep the row over the shorter one.
    let (a, b) = if a.len() < b.len() { (b, a) } else { (a, b) };
    let (a, b, c) = (a.as_bytes(), b.as_bytes(), c.as_bytes());
    let (m, n) = (a.len(), b.len());
    // row[j] holds reach[i][j] for the current i. Each row only depends on the one before it,
    // so a single row of length n + 1 is enough.
    let mut row = vec![false; n + 1];
    for i in 0..=m {
        for j in 0..=n {
            if i == 0 && j == 0 {
                row[0] = true;
                continue;
            }
            let k = i + j - 1;
            let from_above = i > 0 && row[j] && a[i - 1] == c[k];
            let from_left = j > 0 && row[j - 1] && b[j - 1] == c[k];
            row[j] = from_above || from_left;
        }
    }
    row[n]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_strings() {
        assert!(is_interleave("", "", ""));
        assert!(is_interleave("", "ab", "ab"));
        assert!(is_interleave("ab", "", "ab"));
    }

    #[test]
    fn simple_interleavings() {
        assert!(is_interleave("a", "b", "ab"));
        assert!(is_interleave("a", "b", "ba"));
        assert!(is_interleave("ab", "cd", "acbd"));
    }

    #[test]
    fn classic_true_and_false_cases() {
        assert!(is_interleave("aabcc", "dbbca", "aadbbcbcac"));
        assert!(!is_interleave("aabcc", "dbbca", "aadbbbaccc"));
    }

    #[test]
    fn length_mismatch_is_rejected() {
        assert!(!is_interleave("ab", "cd", "abcde"));
        assert!(!is_interleave("ab", "cd", "abc"));
    }

    #[test]
    fn order_within_each_string_is_kept() {
        assert!(!is_interleave("ab", "cd", "bacd"));
        assert!(!is_interleave("ab", "cd", "abdc"));
    }

    #[test]
    fn result_does_not_depend_on_argument_order() {
        assert!(is_interleave("ab", "cde", "acbde"));
        assert!(is_interleave("cde", "ab", "acbde"));
        assert!(!is_interleave("cde", "ab", "acebd"));
    }
}
