//! Repeating-key XOR cipher over bytes.

/// XORs each byte of `data` with the key byte at the same position, cycling through `key`.
/// Returns `None` if `key` is empty.
pub fn xor_bytes(_data: &[u8], _key: &[u8]) -> Option<Vec<u8>> {
    todo!()
}
