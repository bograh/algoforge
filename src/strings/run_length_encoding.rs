//! Run-length encoding of text.

/// Encodes `input` as count-then-character runs, e.g. `"AAAB"` becomes `"3A1B"`.
/// Returns `None` if `input` contains an ASCII digit, which would make the
/// encoding ambiguous.
pub fn encode(_input: &str) -> Option<String> {
    todo!()
}

/// Decodes text produced by [`encode`]. Returns `None` when the input is malformed:
/// a run without a count, a zero count, a count without a character, or a count
/// that overflows `usize`.
pub fn decode(_encoded: &str) -> Option<String> {
    todo!()
}
