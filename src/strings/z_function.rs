//! Z-function: linear-time pattern occurrences via the Z-array.

/// Computes the Z-array of `s`: `z[i]` is the length of the longest substring
/// starting at `i` that is also a prefix of `s`. By convention `z[0] = s.len()`.
pub fn z_array<T: PartialEq>(_s: &[T]) -> Vec<usize> {
    todo!()
}

/// Returns the starting index of every occurrence of `pattern` in `text`,
/// including overlapping occurrences. An empty pattern matches nothing.
pub fn find_all<T: PartialEq>(_text: &[T], _pattern: &[T]) -> Vec<usize> {
    todo!()
}
