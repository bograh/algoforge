//! Anagram detection.

/// Returns `true` when `a` and `b` contain exactly the same characters with the
/// same multiplicities, in any order. Comparison is case-sensitive.
pub fn are_anagrams(a: &str, b: &str) -> bool {
    let mut left: Vec<char> = a.chars().collect();
    let mut right: Vec<char> = b.chars().collect();
    if left.len() != right.len() {
        return false;
    }
    left.sort_unstable();
    right.sort_unstable();
    left == right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_anagram_pairs() {
        assert!(are_anagrams("listen", "silent"));
        assert!(are_anagrams("dormitory", "dirtyroom"));
    }

    #[test]
    fn different_letters_or_counts() {
        assert!(!are_anagrams("abc", "abd"));
        assert!(!are_anagrams("a", "aa"));
        assert!(!are_anagrams("aab", "abb"));
    }

    #[test]
    fn empty_strings_are_anagrams() {
        assert!(are_anagrams("", ""));
        assert!(!are_anagrams("", "x"));
    }

    #[test]
    fn comparison_is_case_sensitive() {
        assert!(!are_anagrams("Listen", "silent"));
    }

    #[test]
    fn handles_non_ascii_characters() {
        assert!(are_anagrams("éa", "aé"));
    }
}
