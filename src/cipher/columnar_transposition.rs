//! Columnar transposition cipher.

/// Writes `text` in rows under `key`, then reads the columns in alphabetical key order.
/// Returns `None` if `key` is empty.
pub fn encrypt(text: &str, key: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let key: Vec<char> = key.chars().collect();
    if key.is_empty() {
        return None;
    }
    let mut order: Vec<usize> = (0..key.len()).collect();
    order.sort_by_key(|&j| key[j]);
    let k = key.len();
    Some(
        order
            .iter()
            .flat_map(|&j| chars.iter().skip(j).step_by(k).copied())
            .collect(),
    )
}

/// Reverses [`encrypt`] for the same `key`. Returns `None` if `key` is empty.
pub fn decrypt(cipher: &str, key: &str) -> Option<String> {
    let chars: Vec<char> = cipher.chars().collect();
    let key: Vec<char> = key.chars().collect();
    if key.is_empty() {
        return None;
    }
    let mut order: Vec<usize> = (0..key.len()).collect();
    order.sort_by_key(|&j| key[j]);
    let (n, k) = (chars.len(), key.len());
    let mut slots: Vec<Option<char>> = vec![None; n];
    let mut offset = 0;
    for &j in &order {
        let len = (n + k - 1 - j) / k;
        for t in 0..len {
            slots[j + t * k] = Some(chars[offset + t]);
        }
        offset += len;
    }
    slots.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_known_vector() {
        assert_eq!(
            encrypt("WEAREDISCOVERED", "ZEBRAS").as_deref(),
            Some("EVACDESERODEWIR")
        );
    }

    #[test]
    fn encrypts_short_final_row() {
        assert_eq!(encrypt("ABCDEFG", "BA").as_deref(), Some("BDFACEG"));
        assert_eq!(encrypt("HELLOWORLD", "KEY").as_deref(), Some("EORHLODLWL"));
    }

    #[test]
    fn decrypts_known_vector() {
        assert_eq!(
            decrypt("EVACDESERODEWIR", "ZEBRAS").as_deref(),
            Some("WEAREDISCOVERED")
        );
        assert_eq!(decrypt("BDFACEG", "BA").as_deref(), Some("ABCDEFG"));
    }

    #[test]
    fn empty_key_is_rejected() {
        assert_eq!(encrypt("text", ""), None);
        assert_eq!(decrypt("text", ""), None);
    }

    #[test]
    fn round_trips_for_many_key_lengths() {
        let text = "Columns are read in key order, not in row order.";
        for key in ["a", "ba", "zebras", "keyword", "longerkeyword"] {
            let secret = encrypt(text, key).unwrap();
            assert_eq!(secret.chars().count(), text.chars().count());
            assert_eq!(decrypt(&secret, key).as_deref(), Some(text), "key {key}");
        }
    }

    #[test]
    fn key_longer_than_text() {
        assert_eq!(encrypt("ab", "zyx").as_deref(), Some("ba"));
        assert_eq!(decrypt("ba", "zyx").as_deref(), Some("ab"));
    }
}
