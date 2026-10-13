//! Polybius square: letters as row and column digit pairs.

/// Replaces each letter with its row and column (1 to 5) in the standard square.
/// `J` is folded into `I`; other characters are dropped.
pub fn encode(_text: &str) -> String {
    todo!()
}

/// Reverses [`encode`]. Returns `None` for an odd number of digits or a digit outside 1 to 5.
pub fn decode(_digits: &str) -> Option<String> {
    todo!()
}
