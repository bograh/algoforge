//! Boyer-Moore-Horspool substring search.

/// Returns the starting index of every occurrence of `pattern` in `text`,
/// including overlapping occurrences. An empty pattern matches nothing.
pub fn find_all(text: &[u8], pattern: &[u8]) -> Vec<usize> {
    let (n, m) = (text.len(), pattern.len());
    if m == 0 || m > n {
        return Vec::new();
    }
    let shift = shift_table(pattern);
    let mut matches = Vec::new();
    let mut pos = 0;
    while pos + m <= n {
        if &text[pos..pos + m] == pattern {
            matches.push(pos);
        }
        // The byte aligned with the pattern's last position decides the jump.
        pos += shift[usize::from(text[pos + m - 1])];
    }
    matches
}

/// Returns the starting index of every ASCII case-insensitive occurrence of
/// `pattern` in `text`. Non-ASCII bytes are compared exactly.
pub fn find_all_ignore_ascii_case(text: &[u8], pattern: &[u8]) -> Vec<usize> {
    let lower_text = text.to_ascii_lowercase();
    let lower_pattern = pattern.to_ascii_lowercase();
    find_all(&lower_text, &lower_pattern)
}

/// For each byte value, how far the window may move when that byte sits at
/// its last position. Bytes absent from `pattern[..m - 1]` allow a full shift.
fn shift_table(pattern: &[u8]) -> [usize; 256] {
    let m = pattern.len();
    let mut shift = [m; 256];
    for (i, &b) in pattern[..m - 1].iter().enumerate() {
        shift[usize::from(b)] = m - 1 - i;
    }
    shift
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_overlapping_occurrences() {
        assert_eq!(find_all(b"aaaa", b"aa"), [0, 1, 2]);
        assert_eq!(find_all(b"abcabcabc", b"abc"), [0, 3, 6]);
    }

    #[test]
    fn finds_single_byte_patterns() {
        assert_eq!(find_all(b"banana", b"n"), [2, 4]);
    }

    #[test]
    fn finds_pattern_whose_last_byte_repeats_earlier() {
        assert_eq!(find_all(b"xcabcab", b"cab"), [1, 4]);
    }

    #[test]
    fn no_match_when_absent_or_longer() {
        assert!(find_all(b"abcdef", b"xyz").is_empty());
        assert!(find_all(b"ab", b"abc").is_empty());
        assert!(find_all(b"text", b"").is_empty());
    }

    #[test]
    fn matches_at_both_ends_of_text() {
        assert_eq!(find_all(b"needle in a needle", b"needle"), [0, 12]);
    }

    #[test]
    fn ignore_ascii_case_finds_mixed_case_matches() {
        assert_eq!(
            find_all_ignore_ascii_case(b"Rust rUST RuSt", b"rust"),
            [0, 5, 10]
        );
        assert!(find_all_ignore_ascii_case(b"Hello", b"world").is_empty());
    }
}
