//! Word break.

use std::collections::HashSet;

/// Returns `true` if `text` can be split into one or more words from `words`.
pub fn word_break(text: &str, words: &[&str]) -> bool {
    let dict: HashSet<&str> = words.iter().copied().collect();
    // reachable[i] is true when the prefix `text[..i]` splits into dictionary words.
    let mut reachable = vec![true];
    for end in 1..=text.len() {
        let found = (0..end).any(|start| {
            reachable[start] && text.get(start..end).is_some_and(|w| dict.contains(w))
        });
        reachable.push(found);
    }
    reachable[text.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_text_always_splits() {
        assert!(word_break("", &[]));
        assert!(word_break("", &["a"]));
    }

    #[test]
    fn classic_splits() {
        assert!(word_break("leetcode", &["leet", "code"]));
        assert!(word_break("applepenapple", &["apple", "pen"]));
    }

    #[test]
    fn failing_splits() {
        assert!(!word_break(
            "catsandog",
            &["cats", "dog", "sand", "and", "cat"]
        ));
        assert!(!word_break("abc", &[]));
    }

    #[test]
    fn overlapping_words_need_backtracking() {
        // "aaa" must be cut as "a" + "aa", not greedily as "aa" + "a" alone.
        assert!(word_break("aaaaaaa", &["aaaa", "aaa"]));
        assert!(word_break("aaaa", &["a", "aa"]));
    }

    #[test]
    fn respects_char_boundaries() {
        assert!(word_break("café!", &["café", "!"]));
        assert!(!word_break("café", &["caf"]));
    }
}
