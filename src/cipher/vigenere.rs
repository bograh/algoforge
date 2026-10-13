//! Vigenere polyalphabetic cipher.
//!
//! The Vigenere cipher is a series of Caesar shifts. Each letter of the
//! message is shifted by the position of the matching letter of a repeating
//! keyword, with `a` as 0 through `z` as 25. The same plaintext letter can
//! therefore encrypt to different letters, which defeats simple frequency
//! analysis. For a long enough key it was considered unbreakable for centuries.
//!
//! Only ASCII letters take part. Spaces, digits and punctuation are copied
//! through and do not advance the key, so the key stays aligned with the
//! letters. Keys are case-insensitive. A key with no letters is rejected with
//! `None`, because it would give no shifts at all.
//!
//! How it works: the key is turned into a list of shifts once. Each letter of
//! the message then uses the next shift in that list, cycling back to the
//! start.
//!
//! - Time: O(n + k) for a message of length n and a key of length k
//! - Space: O(n + k) for the output and the key shifts

/// Encrypts `text` by shifting each letter by the next letter of `key`.
///
/// Returns `None` if `key` contains no ASCII letters.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::vigenere::encrypt;
///
/// assert_eq!(encrypt("ATTACKATDAWN", "LEMON").as_deref(), Some("LXFOPVEFRNHR"));
/// ```
pub fn encrypt(text: &str, key: &str) -> Option<String> {
    shift_text(text, key, false)
}

/// Reverses [`encrypt`] for the same `key`.
///
/// Returns `None` if `key` contains no ASCII letters.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::vigenere::decrypt;
///
/// assert_eq!(decrypt("LXFOPVEFRNHR", "lemon").as_deref(), Some("ATTACKATDAWN"));
/// ```
pub fn decrypt(text: &str, key: &str) -> Option<String> {
    shift_text(text, key, true)
}

/// Shared driver for both directions: `decrypt` subtracts each key shift.
fn shift_text(text: &str, key: &str, decrypt: bool) -> Option<String> {
    let shifts = key_shifts(key)?;
    let mut out = String::with_capacity(text.len());
    let mut used = 0;
    for c in text.chars() {
        match letter_base(c) {
            Some(base) => {
                let shift = shifts[used % shifts.len()];
                used += 1;
                let offset = c as u8 - base;
                let moved = if decrypt {
                    (offset + 26 - shift) % 26
                } else {
                    (offset + shift) % 26
                };
                out.push(char::from(base + moved));
            }
            None => out.push(c),
        }
    }
    Some(out)
}

/// Letter shifts (0 to 25) for each letter of `key`, or `None` if there are none.
fn key_shifts(key: &str) -> Option<Vec<u8>> {
    let shifts: Vec<u8> = key
        .chars()
        .filter_map(|c| letter_base(c).map(|base| c as u8 - base))
        .collect();
    (!shifts.is_empty()).then_some(shifts)
}

fn letter_base(c: char) -> Option<u8> {
    match c {
        'a'..='z' => Some(b'a'),
        'A'..='Z' => Some(b'A'),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_textbook_example() {
        assert_eq!(
            encrypt("ATTACKATDAWN", "LEMON").as_deref(),
            Some("LXFOPVEFRNHR")
        );
    }

    #[test]
    fn preserves_case_and_key_is_case_insensitive() {
        assert_eq!(
            encrypt("Attack at Dawn", "lemon").as_deref(),
            Some("Lxfopv ef Rnhr")
        );
    }

    #[test]
    fn non_letters_do_not_consume_key_letters() {
        let plain = encrypt("ATTACK", "LEMON");
        let spaced = encrypt("ATT ACK!", "LEMON");
        assert_eq!(plain.as_deref(), Some("LXFOPV"));
        assert_eq!(spaced.as_deref(), Some("LXF OPV!"));
    }

    #[test]
    fn key_without_letters_is_rejected() {
        assert_eq!(encrypt("hello", ""), None);
        assert_eq!(encrypt("hello", "123 !"), None);
    }

    #[test]
    fn a_key_of_a_leaves_text_unchanged() {
        assert_eq!(
            encrypt("Hello, World", "a").as_deref(),
            Some("Hello, World")
        );
    }

    #[test]
    fn long_key_wraps_around_correctly() {
        assert_eq!(encrypt("aaaa", "bc").as_deref(), Some("bcbc"));
    }

    #[test]
    fn decrypts_textbook_example() {
        assert_eq!(
            decrypt("LXFOPVEFRNHR", "LEMON").as_deref(),
            Some("ATTACKATDAWN")
        );
    }

    #[test]
    fn decrypt_inverts_encrypt() {
        let message = "Meet me at the Old Bridge, 9pm!";
        let secret = encrypt(message, "Sunrise").unwrap();
        assert_eq!(decrypt(&secret, "Sunrise").as_deref(), Some(message));
        assert_eq!(decrypt("abc", "123"), None);
    }
}
