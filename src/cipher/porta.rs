//! Porta cipher.

/// Maps a plain letter index `p` (0..26) under key pair `k` (0..13).
///
/// The first half of the alphabet maps into the second half and back, so applying
/// the function twice returns the original letter.
fn porta_letter(p: u8, k: u8) -> u8 {
    if p < 13 {
        13 + (p + k) % 13
    } else {
        (p - k) % 13
    }
}

/// Encrypts `text` with the Porta cipher, using the letters of `key` to pick the alphabets.
///
/// Returns `None` if `key` is empty or contains a non-letter. The output is upper-case
/// and non-letters in `text` are dropped.
pub fn encrypt(text: &str, key: &str) -> Option<String> {
    let key = key.to_ascii_uppercase();
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_uppercase()) {
        return None;
    }
    // Two key letters share an alphabet, so AB -> 0, CD -> 1, ..., YZ -> 12.
    let pairs: Vec<u8> = key.bytes().map(|b| (b - b'A') / 2).collect();
    let mut out = String::with_capacity(text.len());
    let letters = text.bytes().filter(|b| b.is_ascii_alphabetic());
    for (i, b) in letters.enumerate() {
        let p = b.to_ascii_uppercase() - b'A';
        let k = pairs[i % pairs.len()];
        out.push(char::from(b'A' + porta_letter(p, k)));
    }
    Some(out)
}

/// Decrypts `text` with the Porta cipher. The cipher is its own inverse, so this is
/// the same operation as [`encrypt`].
pub fn decrypt(text: &str, key: &str) -> Option<String> {
    encrypt(text, key)
}
