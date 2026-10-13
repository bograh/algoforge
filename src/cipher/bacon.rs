//! Bacon's cipher: letters as five-symbol groups of A and B.

/// Writes each letter as its five-bit index, using `A` for 0 and `B` for 1.
pub fn encode(_text: &str) -> String {
    todo!()
}

/// Reverses [`encode`]. Returns `None` for a length that is not a multiple of five,
/// for symbols other than `A` and `B`, or for a group above `Z`.
pub fn decode(_code: &str) -> Option<String> {
    todo!()
}
