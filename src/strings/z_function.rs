//! Z-function: linear-time pattern occurrences via the Z-array.
//!
//! The Z-array of a sequence stores, for each position, how far the sequence
//! starting there agrees with its own prefix. A sliding window `[l, r)` of the
//! rightmost match found so far lets each entry reuse earlier work, so the whole
//! array is filled in one pass. Pattern search builds `pattern # text` with a
//! separator that never equals an element, then reads off positions where the
//! Z-value reaches the pattern length.
//!
//! - Time: O(n) for the Z-array of length n; O(n + m) for search
//! - Space: O(n + m)
//! - Works on any slice of `T: PartialEq`

/// Computes the Z-array of `s`: `z[i]` is the length of the longest substring
/// starting at `i` that is also a prefix of `s`. By convention `z[0] = s.len()`.
pub fn z_array<T: PartialEq>(s: &[T]) -> Vec<usize> {
    let n = s.len();
    let mut z = vec![0; n];
    if n == 0 {
        return z;
    }
    z[0] = n;
    // [l, r) is the rightmost window found so far that matches a prefix of `s`.
    let (mut l, mut r) = (0, 0);
    for i in 1..n {
        if i < r {
            z[i] = (r - i).min(z[i - l]);
        }
        while i + z[i] < n && s[z[i]] == s[i + z[i]] {
            z[i] += 1;
        }
        if i + z[i] > r {
            l = i;
            r = i + z[i];
        }
    }
    z
}

/// Returns the starting index of every occurrence of `pattern` in `text`,
/// including overlapping occurrences. An empty pattern matches nothing.
///
/// # Examples
///
/// ```
/// use algoforge::strings::z_function::find_all;
///
/// assert_eq!(find_all(b"abracadabra", b"abra"), [0, 7]);
/// ```
pub fn find_all<T: PartialEq>(text: &[T], pattern: &[T]) -> Vec<usize> {
    let m = pattern.len();
    if m == 0 || m > text.len() {
        return Vec::new();
    }
    // `pattern # text` with a separator that never equals an element.
    let joined: Vec<Option<&T>> = pattern
        .iter()
        .map(Some)
        .chain(std::iter::once(None))
        .chain(text.iter().map(Some))
        .collect();
    let z = z_array(&joined);
    (m + 1..joined.len())
        .filter(|&i| z[i] >= m)
        .map(|i| i - m - 1)
        .collect()
}

/// Returns the length of the smallest period of `s`, i.e. the smallest `p > 0`
/// such that `s[i] == s[i + p]` for every valid `i`. Returns `0` for empty input.
///
/// A string is a repetition of its period exactly when `p` divides `s.len()`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::z_function::smallest_period;
///
/// assert_eq!(smallest_period(b"abcabcabc"), 3);
/// ```
pub fn smallest_period<T: PartialEq>(s: &[T]) -> usize {
    let z = z_array(s);
    (1..=s.len())
        .find(|&p| p == s.len() || z[p] == s.len() - p)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn z_array_known_values() {
        assert_eq!(z_array(b"aaaaa"), [5, 4, 3, 2, 1]);
        assert_eq!(z_array(b"aabxaab"), [7, 1, 0, 0, 3, 1, 0]);
        assert!(z_array::<u8>(&[]).is_empty());
    }

    #[test]
    fn finds_overlapping_occurrences() {
        assert_eq!(find_all(b"aaaa", b"aa"), [0, 1, 2]);
        assert_eq!(find_all(b"abracadabra", b"abra"), [0, 7]);
    }

    #[test]
    fn pattern_equal_to_text() {
        assert_eq!(find_all(b"same", b"same"), [0]);
    }

    #[test]
    fn no_match_when_absent_or_longer() {
        assert!(find_all(b"abcdef", b"xyz").is_empty());
        assert!(find_all(b"ab", b"abc").is_empty());
    }

    #[test]
    fn empty_pattern_matches_nothing() {
        assert!(find_all(b"text", b"").is_empty());
    }

    #[test]
    fn smallest_period_of_repetitions() {
        assert_eq!(smallest_period(b"abcabcabc"), 3);
        assert_eq!(smallest_period(b"aaaa"), 1);
        assert_eq!(smallest_period(b"abcd"), 4);
        assert_eq!(smallest_period(b"abab"), 2);
        assert_eq!(smallest_period::<u8>(&[]), 0);
    }
}
