//! Porta cipher.

/// Encrypts `text` with the Porta cipher, using the letters of `key` to pick the alphabets.
///
/// Returns `None` if `key` is empty or contains a non-letter. The output is upper-case
/// and non-letters in `text` are dropped.
pub fn encrypt(_text: &str, _key: &str) -> Option<String> {
    todo!()
}

/// Decrypts `text` with the Porta cipher. The cipher is its own inverse, so this is
/// the same operation as [`encrypt`].
pub fn decrypt(_text: &str, _key: &str) -> Option<String> {
    todo!()
}
