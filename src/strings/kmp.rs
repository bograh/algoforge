//! Knuth-Morris-Pratt (KMP) substring search.

/// Builds the failure table of `pattern`: for each index `i`, the length of the
/// longest proper prefix of `pattern[..=i]` that is also a suffix of it.
pub fn failure_table<T: PartialEq>(_pattern: &[T]) -> Vec<usize> {
    todo!()
}

/// Returns the starting index of every occurrence of `pattern` in `text`,
/// including overlapping occurrences. An empty pattern matches nothing.
pub fn find_all<T: PartialEq>(_text: &[T], _pattern: &[T]) -> Vec<usize> {
    todo!()
}
