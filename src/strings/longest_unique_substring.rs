//! Longest substring without repeated characters.
//!
//! A sliding window with a `start` index only moves forward. Each character
//! remembers where it last appeared. When a character repeats inside the window,
//! the window restarts just after that earlier occurrence. Positions are byte
//! offsets, so the answer is a slice of the input and multi-byte characters are
//! handled correctly. ASCII characters use a direct table and skip hashing.
//!
//! - Time: O(n) expected
//! - Space: O(min(n, alphabet size)) for the last-seen table

use std::collections::HashMap;

/// Returns the longest substring of `s` that contains no repeated `char`.
///
/// When several substrings tie, the leftmost one is returned.
///
/// # Examples
///
/// ```
/// use algoforge::strings::longest_unique_substring::longest_unique_substring;
///
/// assert_eq!(longest_unique_substring("abcabcbb"), "abc");
/// assert_eq!(longest_unique_substring("pwwkew"), "wke");
/// ```
pub fn longest_unique_substring(s: &str) -> &str {
    // ASCII characters use a direct table; other characters fall back to a map.
    let mut ascii_last = [None::<usize>; 128];
    let mut other_last: HashMap<char, usize> = HashMap::new();
    let mut start = 0;
    let mut best = (0, 0);
    for (i, c) in s.char_indices() {
        let previous = if c.is_ascii() {
            ascii_last[c as usize]
        } else {
            other_last.get(&c).copied()
        };
        if let Some(prev) = previous.filter(|&p| p >= start) {
            start = prev + c.len_utf8();
        }
        if c.is_ascii() {
            ascii_last[c as usize] = Some(i);
        } else {
            other_last.insert(c, i);
        }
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

    #[test]
    fn mixed_ascii_and_multi_byte_repeats() {
        assert_eq!(longest_unique_substring("漢a漢bc"), "a漢bc");
    }
}
