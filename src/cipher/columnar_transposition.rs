//! Columnar transposition cipher.
//!
//! A columnar transposition writes the message in rows whose width is the
//! length of a keyword, then reads the columns out in the alphabetical order
//! of the keyword's letters. The letters are unchanged, only their positions
//! move, so the cipher keeps the letter frequencies of the original text. It
//! was used by hand for a long time, often together with a second transposition
//! to make it harder to break.
//!
//! Column `j` of a key of length `k` holds the characters at positions `j`,
//! `j + k`, `j + 2k` and so on. The columns are read in the order the key
//! letters would sort in. Repeated letters keep their left-to-right order,
//! which makes the permutation well defined for any key.
//!
//! No padding is added. The last row may be short, so the ciphertext has the
//! same length as the plaintext. Decryption works out each column's length
//! from the text length, slices the ciphertext into those columns and places
//! the characters back at their original positions.
//!
//! - Time: O(n + k log k) for a text of length n and a key of length k
//! - Space: O(n) for the output and the position table

/// Writes `text` in rows under `key`, then reads the columns in alphabetical key order.
///
/// Returns `None` if `key` is empty.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::columnar_transposition::encrypt;
///
/// assert_eq!(encrypt("WEAREDISCOVERED", "ZEBRAS").as_deref(), Some("EVACDESERODEWIR"));
/// ```
pub fn encrypt(text: &str, key: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let order = column_order(key)?;
    let k = order.len();
    Some(
        order
            .iter()
            .flat_map(|&j| chars.iter().skip(j).step_by(k).copied())
            .collect(),
    )
}

/// Reverses [`encrypt`] for the same `key`.
///
/// Returns `None` if `key` is empty.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::columnar_transposition::decrypt;
///
/// assert_eq!(decrypt("EVACDESERODEWIR", "ZEBRAS").as_deref(), Some("WEAREDISCOVERED"));
/// ```
pub fn decrypt(cipher: &str, key: &str) -> Option<String> {
    let chars: Vec<char> = cipher.chars().collect();
    let order = column_order(key)?;
    let (n, k) = (chars.len(), order.len());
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

/// Column indices of `key` in the order they are read: sorted by letter.
///
/// The sort is stable, so repeated letters keep their left-to-right order.
fn column_order(key: &str) -> Option<Vec<usize>> {
    let key: Vec<char> = key.chars().collect();
    if key.is_empty() {
        return None;
    }
    let mut order: Vec<usize> = (0..key.len()).collect();
    order.sort_by_key(|&j| key[j]);
    Some(order)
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

    #[test]
    fn repeated_key_letters_keep_left_to_right_order() {
        assert_eq!(encrypt("ABCDEF", "BAB").as_deref(), Some("BEADCF"));
        assert_eq!(decrypt("BEADCF", "BAB").as_deref(), Some("ABCDEF"));
    }
}
