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
