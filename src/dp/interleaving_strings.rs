//! Interleaving strings.

/// Returns `true` if `c` can be formed by interleaving `a` and `b`, keeping the order of each.
pub fn is_interleave(a: &str, b: &str, c: &str) -> bool {
    let (a, b, c) = (a.as_bytes(), b.as_bytes(), c.as_bytes());
    let (m, n) = (a.len(), b.len());
    if m + n != c.len() {
        return false;
    }
    // reach[i][j] is true when a[..i] and b[..j] can interleave to form c[..i + j].
    let mut reach = vec![vec![false; n + 1]; m + 1];
    reach[0][0] = true;
    for i in 0..=m {
        for j in 0..=n {
            if i == 0 && j == 0 {
                continue;
            }
            let k = i + j - 1;
            let from_a = i > 0 && reach[i - 1][j] && a[i - 1] == c[k];
            let from_b = j > 0 && reach[i][j - 1] && b[j - 1] == c[k];
            reach[i][j] = from_a || from_b;
        }
    }
    reach[m][n]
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
}
