//! Monoalphabetic substitution cipher.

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
pub fn encrypt(text: &str, key: &str) -> Option<String> {
    parse_key(key).map(|map| apply(text, &map))
}

/// Decrypts `text` that was produced by [`encrypt`] with the same `key`.
///
/// Returns `None` if `key` is not a permutation of the alphabet.
pub fn decrypt(text: &str, key: &str) -> Option<String> {
    parse_key(key).map(|map| apply(text, &invert(&map)))
}
