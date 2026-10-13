//! Monoalphabetic substitution cipher.
//!
//! Every plain letter is replaced by a fixed cipher letter taken from a 26-letter
//! key that must be a permutation of the alphabet. Decryption applies the inverse
//! permutation. Case is preserved and other characters pass through unchanged.
//!
//! - Time: O(n) for a text of n characters, plus O(1) to validate the key
//! - Space: O(n) for the output
//! - Weakness: letter frequencies survive substitution, so short texts are easy to attack

/// Parses a 26-letter key into a map from each plain letter index to its cipher letter.
fn parse_key(key: &str) -> Option<[u8; 26]> {
    let bytes = key.as_bytes();
    if bytes.len() != 26 {
        return None;
    }
    let mut map = [0u8; 26];
    let mut seen = [false; 26];
    for (i, &b) in bytes.iter().enumerate() {
        let upper = b.to_ascii_uppercase();
        if !upper.is_ascii_uppercase() {
            return None;
        }
        let idx = usize::from(upper - b'A');
        if seen[idx] {
            return None;
        }
        seen[idx] = true;
        map[i] = upper;
    }
    Some(map)
}

/// Inverts a substitution map so that cipher letters map back to plain letters.
fn invert(map: &[u8; 26]) -> [u8; 26] {
    let mut inverse = [0u8; 26];
    for (i, &cipher) in map.iter().enumerate() {
        inverse[usize::from(cipher - b'A')] = b'A' + i as u8;
    }
    inverse
}

/// Replaces each ASCII letter using `map`, keeping its case. Other characters pass through.
fn apply(text: &str, map: &[u8; 26]) -> String {
    text.chars()
        .map(|c| match c {
            'a'..='z' => char::from(map[usize::from(c as u8 - b'a')]).to_ascii_lowercase(),
            'A'..='Z' => char::from(map[usize::from(c as u8 - b'A')]),
            _ => c,
        })
        .collect()
}

/// Encrypts `text` by replacing each letter according to a 26-letter `key`.
///
/// Returns `None` if `key` is not a permutation of the alphabet.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::substitution::encrypt;
///
/// let key = "ZYXWVUTSRQPONMLKJIHGFEDCBA";
/// assert_eq!(encrypt("Hello", key).as_deref(), Some("Svool"));
/// ```
pub fn encrypt(text: &str, key: &str) -> Option<String> {
    parse_key(key).map(|map| apply(text, &map))
}

/// Reports whether `key` is a usable 26-letter substitution key.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::substitution::is_valid_key;
///
/// assert!(is_valid_key("ZYXWVUTSRQPONMLKJIHGFEDCBA"));
/// assert!(!is_valid_key("ABC"));
/// ```
pub fn is_valid_key(key: &str) -> bool {
    parse_key(key).is_some()
}

/// Decrypts `text` that was produced by [`encrypt`] with the same `key`.
///
/// Returns `None` if `key` is not a permutation of the alphabet.
pub fn decrypt(text: &str, key: &str) -> Option<String> {
    parse_key(key).map(|map| apply(text, &invert(&map)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ATBASH: &str = "ZYXWVUTSRQPONMLKJIHGFEDCBA";

    #[test]
    fn rejects_invalid_keys() {
        assert_eq!(encrypt("A", "SHORT"), None);
        assert_eq!(encrypt("A", "AAAAAAAAAAAAAAAAAAAAAAAAAA"), None);
        assert_eq!(encrypt("A", "1BCDEFGHIJKLMNOPQRSTUVWXYZ"), None);
    }

    #[test]
    fn is_valid_key_agrees_with_encrypt() {
        assert!(is_valid_key(ATBASH));
        assert!(is_valid_key("qwertyuiopasdfghjklzxcvbnm"));
        assert!(!is_valid_key("QWERTYUIOPASDFGHJKLZXCVBN"));
        assert!(!is_valid_key(""));
    }

    #[test]
    fn empty_text_gives_empty_output() {
        assert_eq!(encrypt("", ATBASH), Some(String::new()));
        assert_eq!(decrypt("", ATBASH), Some(String::new()));
    }

    #[test]
    fn atbash_reverses_the_alphabet_and_keeps_case() {
        assert_eq!(
            encrypt("Hello, World!", ATBASH).as_deref(),
            Some("Svool, Dliow!")
        );
    }

    #[test]
    fn round_trips_with_shuffled_key() {
        let key = "QWERTYUIOPASDFGHJKLZXCVBNM";
        let cipher = encrypt("The quick brown fox", key).unwrap();
        assert_eq!(
            decrypt(&cipher, key).as_deref(),
            Some("The quick brown fox")
        );
    }
}
