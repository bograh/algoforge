//! Knuth-Morris-Pratt (KMP) substring search.

/// Builds the failure table of `pattern`: for each index `i`, the length of the
/// longest proper prefix of `pattern[..=i]` that is also a suffix of it.
pub fn failure_table<T: PartialEq>(pattern: &[T]) -> Vec<usize> {
    let mut table = vec![0; pattern.len()];
    let mut k = 0;
    for i in 1..pattern.len() {
        while k > 0 && pattern[i] != pattern[k] {
            k = table[k - 1];
        }
        if pattern[i] == pattern[k] {
            k += 1;
        }
        table[i] = k;
    }
    table
}

/// Returns the starting index of every occurrence of `pattern` in `text`,
/// including overlapping occurrences. An empty pattern matches nothing.
pub fn find_all<T: PartialEq>(text: &[T], pattern: &[T]) -> Vec<usize> {
    if pattern.is_empty() || pattern.len() > text.len() {
        return Vec::new();
    }
    let table = failure_table(pattern);
    let mut matches = Vec::new();
    let mut k = 0;
    for (i, item) in text.iter().enumerate() {
        while k > 0 && *item != pattern[k] {
            k = table[k - 1];
        }
        if *item == pattern[k] {
            k += 1;
        }
        if k == pattern.len() {
            matches.push(i + 1 - k);
            k = table[k - 1];
        }
    }
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failure_table_matches_textbook_example() {
        assert_eq!(failure_table(b"ababaca"), [0, 0, 1, 2, 3, 0, 1]);
        assert_eq!(failure_table(b"aaaa"), [0, 1, 2, 3]);
        assert!(failure_table::<u8>(&[]).is_empty());
    }

    #[test]
    fn finds_overlapping_occurrences() {
        assert_eq!(find_all(b"aaaa", b"aa"), [0, 1, 2]);
        assert_eq!(find_all(b"abababa", b"aba"), [0, 2, 4]);
    }

    #[test]
    fn finds_occurrences_in_mixed_text() {
        assert_eq!(find_all(b"abcabcab", b"abcab"), [0, 3]);
        assert_eq!(find_all(b"xxhelloxhello", b"hello"), [2, 8]);
    }

    #[test]
    fn no_match_when_pattern_absent_or_longer() {
        assert!(find_all(b"abcdef", b"xyz").is_empty());
        assert!(find_all(b"ab", b"abc").is_empty());
    }

    #[test]
    fn empty_pattern_matches_nothing() {
        assert!(find_all(b"anything", b"").is_empty());
    }
}
