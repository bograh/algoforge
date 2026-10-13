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
