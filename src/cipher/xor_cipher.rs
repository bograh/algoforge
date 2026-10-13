//! Repeating-key XOR cipher over bytes.

/// XORs each byte of `data` with the key byte at the same position, cycling through `key`.
/// Returns `None` if `key` is empty.
pub fn xor_bytes(data: &[u8], key: &[u8]) -> Option<Vec<u8>> {
    if key.is_empty() {
        return None;
    }
    Some(
        data.iter()
            .zip(key.iter().cycle())
            .map(|(d, k)| d ^ k)
            .collect(),
    )
}
