//! Full text justification into fixed-width lines.

/// Packs words greedily into lines of exactly `width` characters, padding
/// gaps so both margins align. Returns `None` if a word is wider than `width`.
pub fn text_justify<S: AsRef<str>>(_words: &[S], _width: usize) -> Option<Vec<String>> {
    todo!()
}
