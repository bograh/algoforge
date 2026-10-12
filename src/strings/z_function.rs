//! Z-function: linear-time pattern occurrences via the Z-array.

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
