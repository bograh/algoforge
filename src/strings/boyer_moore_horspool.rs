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
