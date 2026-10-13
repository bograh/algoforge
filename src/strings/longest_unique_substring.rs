//! Longest substring without repeated characters.

use std::collections::HashMap;

/// Returns the longest substring of `s` that contains no repeated `char`.
///
/// When several substrings tie, the leftmost one is returned.
pub fn longest_unique_substring(s: &str) -> &str {
    let mut last_seen: HashMap<char, usize> = HashMap::new();
    let mut start = 0;
    let mut best = (0, 0);
    for (i, c) in s.char_indices() {
        if let Some(&prev) = last_seen.get(&c) {
            if prev >= start {
                start = prev + c.len_utf8();
            }
        }
        last_seen.insert(c, i);
        let end = i + c.len_utf8();
        if end - start > best.1 - best.0 {
            best = (start, end);
        }
    }
    &s[best.0..best.1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_examples() {
        assert_eq!(longest_unique_substring("abcabcbb"), "abc");
        assert_eq!(longest_unique_substring("pwwkew"), "wke");
        assert_eq!(longest_unique_substring("dvdf"), "vdf");
    }

    #[test]
    fn all_same_character() {
        assert_eq!(longest_unique_substring("bbbbb"), "b");
    }

    #[test]
    fn empty_string() {
        assert_eq!(longest_unique_substring(""), "");
    }

    #[test]
    fn ties_return_the_leftmost() {
        assert_eq!(longest_unique_substring("abba"), "ab");
    }

    #[test]
    fn multi_byte_characters() {
        assert_eq!(longest_unique_substring("aé漢é"), "aé漢");
    }
}
