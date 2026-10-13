//! Beaufort reciprocal cipher.
//!
//! The Beaufort cipher is a polyalphabetic substitution closely related to
//! the Vigenere cipher. Where the Vigenere computes `plain + key`, Beaufort
//! computes `key - plain` modulo 26, so each letter of the key is a reflection
//! instead of a shift. The key letters are taken in turn and cycle as in
//! Vigenere. Non-letters are copied through and do not use up a key letter.
//!
//! The map is an involution: applying it twice gives back the original. For
//! each key letter `k` and plain letter `p`, `k - (k - p) = p`. That is why
//! [`decrypt`] runs the same code as [`encrypt`], and why the cipher can be
//! used in either direction on the same machine.
//!
//! A key that contains no letters gives no key letters to cycle through, so
//! both functions return `None`. Case is kept in the output.
//!
//! - Time: O(n + k) for a text of length n and a key of length k
//! - Space: O(n + k) for the output and the key letters

/// Replaces each letter with `key - letter (mod 26)`, using the key letters in turn.
///
/// Returns `None` if `key` contains no ASCII letters.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::beaufort::encrypt;
///
/// assert_eq!(
///     encrypt("DEFENDTHEEASTWALL", "FORTIFICATION").as_deref(),
///     Some("CKMPVCPVWPIWUJOGI")
/// );
/// ```
pub fn encrypt(text: &str, key: &str) -> Option<String> {
    transform(text, key)
}

/// Reverses [`encrypt`] for the same key.
///
/// The Beaufort map is its own inverse, so this applies the same transform.
/// Returns `None` if `key` contains no ASCII letters.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::beaufort::decrypt;
///
/// assert_eq!(
///     decrypt("CKMPVCPVWPIWUJOGI", "FORTIFICATION").as_deref(),
///     Some("DEFENDTHEEASTWALL")
/// );
/// ```
pub fn decrypt(text: &str, key: &str) -> Option<String> {
    transform(text, key)
}

/// The shared map `key - letter (mod 26)`, used by both directions.
fn transform(text: &str, key: &str) -> Option<String> {
    let shifts: Vec<u8> = key.chars().filter_map(letter_index).collect();
    if shifts.is_empty() {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut used = 0;
    for c in text.chars() {
        match c {
            'a'..='z' | 'A'..='Z' => {
                let base = if c.is_ascii_lowercase() { b'a' } else { b'A' };
                let plain = c as u8 - base;
                let key_letter = shifts[used % shifts.len()];
                used += 1;
                out.push(char::from(base + (key_letter + 26 - plain) % 26));
            }
            _ => out.push(c),
        }
    }
    Some(out)
}

/// Index (0 to 25) of an ASCII letter in the alphabet, ignoring case.
fn letter_index(c: char) -> Option<u8> {
    match c {
        'a'..='z' => Some(c as u8 - b'a'),
        'A'..='Z' => Some(c as u8 - b'A'),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_published_vector() {
        assert_eq!(
            encrypt("DEFENDTHEEASTWALL", "FORTIFICATION").as_deref(),
            Some("CKMPVCPVWPIWUJOGI")
        );
    }

    #[test]
    fn applies_the_map_twice_to_recover_the_text() {
        let text = "DEFENDTHEEASTWALL";
        let once = encrypt(text, "FORTIFICATION").unwrap();
        assert_eq!(encrypt(&once, "FORTIFICATION").as_deref(), Some(text));
    }

    #[test]
    fn single_key_letter_reflects_each_letter() {
        assert_eq!(encrypt("abc", "a").as_deref(), Some("azy"));
    }

    #[test]
    fn keeps_case_and_skips_non_letters_in_key_position() {
        assert_eq!(
            encrypt("Attack at dawn!", "lemon").as_deref(),
            Some("Lltolb et lnpr!")
        );
    }

    #[test]
    fn key_without_letters_is_rejected() {
        assert_eq!(encrypt("hello", ""), None);
        assert_eq!(encrypt("hello", "42"), None);
    }

    #[test]
    fn empty_text_gives_empty_output() {
        assert_eq!(encrypt("", "key").as_deref(), Some(""));
    }

    #[test]
    fn decrypt_matches_encrypt_on_the_same_input() {
        let text = "Reciprocal, both ways!";
        let secret = encrypt(text, "Sunrise").unwrap();
        assert_eq!(decrypt(&secret, "Sunrise").as_deref(), Some(text));
        assert_eq!(decrypt("abc", ""), None);
    }
}
