//! Scytale transposition cipher.

/// Encrypts `text` by writing it in rows of `columns` characters and reading the
/// result column by column. Returns `None` if `columns` is zero.
pub fn encrypt(_text: &str, _columns: usize) -> Option<String> {
    todo!()
}

/// Reverses [`encrypt`], returning the plaintext including any trailing padding.
/// Returns `None` if `columns` is zero or `text` does not fill whole columns.
pub fn decrypt(_text: &str, _columns: usize) -> Option<String> {
    todo!()
}
