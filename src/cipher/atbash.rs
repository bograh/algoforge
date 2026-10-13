//! Atbash reversed-alphabet cipher.

/// Maps each ASCII letter to its mirror in the alphabet (`a` to `z`, `B` to `Y`).
/// Applying it twice gives the input back.
pub fn atbash(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'a'..='z' => char::from(b'z' - (c as u8 - b'a')),
            'A'..='Z' => char::from(b'Z' - (c as u8 - b'A')),
            _ => c,
        })
        .collect()
}
