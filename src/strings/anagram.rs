//! Anagram detection.
//!
//! Two strings are anagrams when their sorted characters match. Sorting each
//! side once gives the canonical key; grouping uses that key as the map key, so
//! all anagrams of a word land in the same bucket.
//!
//! - Time: O(n log n) per word for the sort; grouping adds O(log g) per insert
//!   for g distinct keys
//! - Space: O(total length) for the keys and groups
//! - Compares Unicode scalar values, so `é` is one character

use std::collections::BTreeMap;

/// Returns `true` when `a` and `b` contain exactly the same characters with the
/// same multiplicities, in any order. Comparison is case-sensitive.
///
/// # Examples
///
/// ```
/// use algoforge::strings::anagram::are_anagrams;
///
/// assert!(are_anagrams("listen", "silent"));
/// assert!(!are_anagrams("Listen", "silent"));
/// ```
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

/// Groups `words` so that each group holds mutual anagrams. Groups are ordered by
/// their canonical letter key, and words keep their input order inside a group.
///
/// # Examples
///
/// ```
/// use algoforge::strings::anagram::group_anagrams;
///
/// let groups = group_anagrams(&["tan", "nat", "bat"]);
/// assert_eq!(groups, [vec!["bat"], vec!["tan", "nat"]]);
/// ```
pub fn group_anagrams<'a>(words: &[&'a str]) -> Vec<Vec<&'a str>> {
    let mut groups: BTreeMap<Vec<char>, Vec<&'a str>> = BTreeMap::new();
    for &word in words {
        let mut key: Vec<char> = word.chars().collect();
        key.sort_unstable();
        groups.entry(key).or_default().push(word);
    }
    groups.into_values().collect()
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

    #[test]
    fn groups_words_by_letter_multiset() {
        let words = ["eat", "tea", "tan", "ate", "nat", "bat"];
        assert_eq!(
            group_anagrams(&words),
            [vec!["bat"], vec!["eat", "tea", "ate"], vec!["tan", "nat"]]
        );
    }

    #[test]
    fn grouping_empty_input_gives_no_groups() {
        assert!(group_anagrams(&[]).is_empty());
    }
}
