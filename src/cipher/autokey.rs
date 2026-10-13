//! Autokey cipher with a plaintext-extended key stream.
//!
//! The Vigenere cipher repeats its keyword, so a repeated pattern in the
//! ciphertext can reveal the key length. Autokey removes the repetition by
//! extending the key stream with the plaintext itself. The keyword is used
//! first, and each later position is keyed by the plaintext letter that came
//! before it, so the stream never repeats.
//!
//! Encryption adds each stream letter to the plaintext letter. Decryption
//! subtracts each stream letter from the ciphertext letter, recovers the
//! plaintext letter, and appends it to the stream. Only ASCII letters take
//! part, so case is kept, other characters pass through, and they do not
//! consume key letters. A key with no letters returns `None`.
//!
//! - Time: O(n + k) for a text of length n and a key of length k
//! - Space: O(n + k) for the output and the key stream

/// Encrypts letters by adding a key stream made of `key` followed by the plaintext.
///
/// Returns `None` if `key` contains no ASCII letters.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::autokey::encrypt;
///
/// assert_eq!(encrypt("ATTACKATDAWN", "QUEEN").as_deref(), Some("QNXEPKTMDCGN"));
/// ```
pub fn encrypt(text: &str, key: &str) -> Option<String> {
    let mut stream: Vec<u8> = key.chars().filter_map(letter_index).collect();
    if stream.is_empty() {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut used = 0;
    for c in text.chars() {
        match c {
            'a'..='z' | 'A'..='Z' => {
                let base = if c.is_ascii_lowercase() { b'a' } else { b'A' };
                let plain = c as u8 - base;
                let shift = stream[used];
                used += 1;
                stream.push(plain);
                out.push(char::from(base + (plain + shift) % 26));
            }
            _ => out.push(c),
        }
    }
    Some(out)
}

/// Reverses [`encrypt`] for the same key.
///
/// Each recovered plaintext letter is appended to the key stream, exactly as
/// encryption does, so the same stream is rebuilt on the way back.
/// Returns `None` if `key` contains no ASCII letters.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::autokey::decrypt;
///
/// assert_eq!(decrypt("QNXEPKTMDCGN", "QUEEN").as_deref(), Some("ATTACKATDAWN"));
/// ```
pub fn decrypt(cipher: &str, key: &str) -> Option<String> {
    let mut stream: Vec<u8> = key.chars().filter_map(letter_index).collect();
    if stream.is_empty() {
        return None;
    }
    let mut out = String::with_capacity(cipher.len());
    let mut used = 0;
    for c in cipher.chars() {
        match c {
            'a'..='z' | 'A'..='Z' => {
                let base = if c.is_ascii_lowercase() { b'a' } else { b'A' };
                let shift = stream[used];
                used += 1;
                let plain = (c as u8 - base + 26 - shift) % 26;
                stream.push(plain);
                out.push(char::from(base + plain));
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
    fn encrypts_known_vector() {
        assert_eq!(
            encrypt("ATTACKATDAWN", "QUEEN").as_deref(),
            Some("QNXEPKTMDCGN")
        );
    }

    #[test]
    fn key_letters_are_case_insensitive() {
        assert_eq!(
            encrypt("Attack at dawn", "lemon").as_deref(),
            Some("Lxfopk tm dcgn")
        );
    }

    #[test]
    fn plaintext_extends_the_key_stream() {
        // After the keyword, each key letter is the plaintext letter before it.
        assert_eq!(encrypt("AAAA", "B").as_deref(), Some("BAAA"));
        assert_eq!(encrypt("ZZ", "A").as_deref(), Some("ZY"));
    }

    #[test]
    fn non_letters_do_not_use_key_letters() {
        assert_eq!(encrypt("A T", "Q").as_deref(), Some("Q T"));
    }

    #[test]
    fn key_without_letters_is_rejected() {
        assert_eq!(encrypt("hello", ""), None);
        assert_eq!(encrypt("hello", "1 2"), None);
    }

    #[test]
    fn decrypts_known_vector() {
        assert_eq!(
            decrypt("QNXEPKTMDCGN", "QUEEN").as_deref(),
            Some("ATTACKATDAWN")
        );
        assert_eq!(
            decrypt("Lxfopk tm dcgn", "lemon").as_deref(),
            Some("Attack at dawn")
        );
    }

    #[test]
    fn decrypt_inverts_encrypt() {
        let text = "Autokey feeds the message back into the key, 2026!";
        for key in ["q", "queen", "a longer keyword"] {
            let secret = encrypt(text, key).unwrap();
            assert_eq!(decrypt(&secret, key).as_deref(), Some(text), "key {key}");
        }
        assert_eq!(decrypt("abc", ""), None);
    }
}
