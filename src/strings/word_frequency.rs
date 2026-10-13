//! Word frequency counting.

use std::collections::BTreeMap;

/// Counts how often each word occurs in `text`. Words are maximal runs of
/// alphabetic characters, compared case-insensitively and stored lowercase.
pub fn count_words(text: &str) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for word in text.split(|c: char| !c.is_alphabetic()) {
        if word.is_empty() {
            continue;
        }
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    counts
}
