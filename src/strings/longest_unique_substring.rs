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
