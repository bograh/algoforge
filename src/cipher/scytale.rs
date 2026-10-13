//! Scytale transposition cipher.

/// Encrypts `text` by writing it in rows of `columns` characters and reading the
/// result column by column.
///
/// The last row is padded with spaces. Returns `None` if `columns` is zero.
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
