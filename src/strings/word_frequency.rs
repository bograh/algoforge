//! Word frequency counting.

use std::collections::BTreeMap;

/// Counts how often each word occurs in `text`. Words are maximal runs of
/// alphabetic characters, compared case-insensitively and stored lowercase.
pub fn count_words(_text: &str) -> BTreeMap<String, usize> {
    todo!()
}
