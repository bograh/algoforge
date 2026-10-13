//! Scytale transposition cipher.
//!
//! The scytale is a Spartan rod: the strip of leather is wrapped around it and
//! the message is written along the rod, so the text reads as scrambled rows
//! when unwrapped. This is a columnar transposition. The plaintext is written
//! into rows of `columns` characters (the rod's circumference). The ciphertext
//! reads those columns top to bottom, left to right. Decryption reverses the
//! reading order. The cipher only moves characters around, so it offers no
//! secrecy against anyone who can try different column counts.
//!
//! - Time: O(n) for a text of n characters
//! - Space: O(n) for the character buffer and output

/// Encrypts `text` by writing it in rows of `columns` characters and reading the
/// result column by column.
///
/// The last row is padded with spaces. Returns `None` if `columns` is zero.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::scytale::encrypt;
///
/// assert_eq!(encrypt("HELLOWORLD", 5).as_deref(), Some("HWEOLRLLOD"));
/// ```
pub fn encrypt(text: &str, columns: usize) -> Option<String> {
    if columns == 0 {
        return None;
    }
    let mut chars: Vec<char> = text.chars().collect();
    let rows = chars.len().div_ceil(columns);
    chars.resize(rows * columns, ' ');
    let mut out = String::with_capacity(chars.len());
    for c in 0..columns {
        for r in 0..rows {
            out.push(chars[r * columns + c]);
        }
    }
    Some(out)
}

/// Reverses [`encrypt`], returning the plaintext including any trailing padding.
///
/// Returns `None` if `columns` is zero or `text` does not fill whole columns.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::scytale::{decrypt, encrypt};
///
/// let cipher = encrypt("HELLO", 3).unwrap();
/// assert_eq!(decrypt(&cipher, 3).as_deref(), Some("HELLO "));
/// ```
pub fn decrypt(text: &str, columns: usize) -> Option<String> {
    if columns == 0 {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.len() % columns != 0 {
        return None;
    }
    let rows = chars.len() / columns;
    let mut out = String::with_capacity(chars.len());
    for r in 0..rows {
        for c in 0..columns {
            out.push(chars[c * rows + r]);
        }
    }
    Some(out)
}

/// Like [`decrypt`], but strips trailing spaces added as padding by [`encrypt`].
///
/// Plaintext that genuinely ends in spaces loses them too.
pub fn decrypt_trimmed(text: &str, columns: usize) -> Option<String> {
    decrypt(text, columns).map(|plain| plain.trim_end_matches(' ').to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_rows_read_by_columns() {
        assert_eq!(encrypt("HELLOWORLD", 5).as_deref(), Some("HWEOLRLLOD"));
    }

    #[test]
    fn short_last_row_is_padded_with_spaces() {
        assert_eq!(encrypt("HELLO", 3).as_deref(), Some("HLEOL "));
    }

    #[test]
    fn decrypt_inverts_encrypt() {
        let text = "HELLOWORLD";
        let cipher = encrypt(text, 5).unwrap();
        assert_eq!(decrypt(&cipher, 5).as_deref(), Some(text));
    }

    #[test]
    fn decrypt_keeps_padding() {
        assert_eq!(decrypt("HLEOL ", 3).as_deref(), Some("HELLO "));
    }

    #[test]
    fn zero_columns_is_rejected() {
        assert_eq!(encrypt("HELLO", 0), None);
        assert_eq!(decrypt("HELLO", 0), None);
    }

    #[test]
    fn partial_columns_are_rejected_when_decrypting() {
        assert_eq!(decrypt("HELLO", 3), None);
    }

    #[test]
    fn empty_text_stays_empty() {
        assert_eq!(encrypt("", 4).as_deref(), Some(""));
        assert_eq!(decrypt("", 4).as_deref(), Some(""));
    }

    #[test]
    fn trimmed_decrypt_removes_padding() {
        assert_eq!(decrypt_trimmed("HLEOL ", 3).as_deref(), Some("HELLO"));
        let cipher = encrypt("HELLO", 3).unwrap();
        assert_eq!(decrypt_trimmed(&cipher, 3).as_deref(), Some("HELLO"));
    }
}
