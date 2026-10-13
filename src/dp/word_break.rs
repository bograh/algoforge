//! Word break.
//!
//! Decides whether a string can be cut into a sequence of dictionary words.
//! `reachable[i]` records whether the prefix `text[..i]` can be segmented. Each
//! prefix end is checked against every start that is at most one longest word
//! away, and a `HashSet` answers membership for each candidate piece.
//!
//! [`segment`] also records the start of the last word for each prefix, so one
//! valid split can be rebuilt by walking back from the end of the text.
//!
//! - Time: O(n * L) substring lookups, where L is the longest dictionary word
//! - Space: O(n) for the prefix table plus the hashed dictionary
//! - Slices are taken with `str::get`, so only UTF-8 character boundaries match

use std::collections::HashSet;

/// Returns `true` if `text` can be split into words from `words`.
///
/// # Examples
///
/// ```
/// use algoforge::dp::word_break::word_break;
///
/// assert!(word_break("applepenapple", &["apple", "pen"]));
/// assert!(!word_break("catsandog", &["cats", "dog", "sand", "and", "cat"]));
/// ```
pub fn word_break(text: &str, words: &[&str]) -> bool {
    segment(text, words).is_some()
}

/// Returns one split of `text` into dictionary words, or `None` if none exists.
///
/// An empty `text` splits into an empty list of words.
///
/// # Examples
///
/// ```
/// use algoforge::dp::word_break::segment;
///
/// let split = segment("pineapplepen", &["pine", "apple", "pen"]);
/// assert_eq!(split, Some(vec!["pine", "apple", "pen"]));
/// ```
pub fn segment<'a>(text: &str, words: &[&'a str]) -> Option<Vec<&'a str>> {
    let dict: HashSet<&'a str> = words.iter().copied().collect();
    // No word longer than this can end at a given position, so the scan is bounded.
    let longest = words.iter().map(|w| w.len()).max().unwrap_or(0);
    // reachable[i] is true when `text[..i]` splits into words, and back[i] is the
    // start of the last word of such a split.
    let mut reachable = vec![true];
    let mut back = vec![0];
    for end in 1..=text.len() {
        let lowest = end.saturating_sub(longest);
        let found = (lowest..end).find(|&start| {
            reachable[start] && text.get(start..end).is_some_and(|w| dict.contains(w))
        });
        reachable.push(found.is_some());
        back.push(found.unwrap_or(0));
    }

    if !reachable[text.len()] {
        return None;
    }
    let mut pieces = Vec::new();
    let mut end = text.len();
    while end > 0 {
        let start = back[end];
        let piece = text.get(start..end)?;
        pieces.push(*dict.get(piece)?);
        end = start;
    }
    pieces.reverse();
    Some(pieces)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_text_always_splits() {
        assert!(word_break("", &[]));
        assert!(word_break("", &["a"]));
        assert_eq!(segment("", &["a"]), Some(vec![]));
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

    #[test]
    fn segment_returns_valid_split() {
        let words = ["pen", "apple", "applepen", "pine", "pineapple"];
        let split = segment("pineapplepenapple", &words).expect("splittable");
        assert_eq!(split.concat(), "pineapplepenapple");
        assert!(split.iter().all(|w| words.contains(w)));
    }

    #[test]
    fn segment_reports_failure() {
        assert_eq!(segment("catsx", &["cats", "cat"]), None);
    }
}
