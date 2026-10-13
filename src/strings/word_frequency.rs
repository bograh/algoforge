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

/// Returns the `n` most frequent words, most frequent first. Ties are broken
/// alphabetically so the order is deterministic.
pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    let mut ranked: Vec<(String, usize)> = count_words(text).into_iter().collect();
    ranked.sort_by(|(wa, ca), (wb, cb)| cb.cmp(ca).then_with(|| wa.cmp(wb)));
    ranked.truncate(n);
    ranked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_repeated_words() {
        let counts = count_words("the cat and the hat");
        assert_eq!(counts["the"], 2);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn counting_ignores_case_and_punctuation() {
        let counts = count_words("Rust, rust! RUST? (rust)");
        assert_eq!(counts.get("rust"), Some(&4));
        assert_eq!(counts.len(), 1);
    }

    #[test]
    fn digits_and_symbols_split_words() {
        let counts = count_words("abc123def a-b");
        assert_eq!(counts.get("abc"), Some(&1));
        assert_eq!(counts.get("def"), Some(&1));
        assert_eq!(counts.get("a"), Some(&1));
        assert_eq!(counts.get("b"), Some(&1));
    }

    #[test]
    fn empty_text_has_no_counts() {
        assert!(count_words("").is_empty());
        assert!(count_words("  ,.; ").is_empty());
    }

    #[test]
    fn handles_non_ascii_letters() {
        let counts = count_words("Café café CAFÉ");
        assert_eq!(counts.get("café"), Some(&3));
    }

    #[test]
    fn top_words_sorted_by_count_then_name() {
        let top = top_words("b a b c a b", 2);
        assert_eq!(top, [("b".to_string(), 3), ("a".to_string(), 2)]);
        assert_eq!(top_words("x y", 10).len(), 2);
        assert!(top_words("x", 0).is_empty());
    }
}
