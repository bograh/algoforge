//! One-time pad: XOR a message with a key of at least the same length.

/// XORs `data` with the matching prefix of `pad`.
///
/// Encryption and decryption are the same operation. Returns `None` if `pad`
/// is shorter than `data`.
pub fn apply_pad(data: &[u8], pad: &[u8]) -> Option<Vec<u8>> {
    if pad.len() < data.len() {
        return None;
    }
    Some(data.iter().zip(pad).map(|(d, k)| d ^ k).collect())
}
