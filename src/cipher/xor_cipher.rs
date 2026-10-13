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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_known_vector() {
        assert_eq!(
            xor_bytes(b"Hello", b"key"),
            Some(vec![0x23, 0x00, 0x15, 0x07, 0x0a])
        );
    }

    #[test]
    fn single_byte_key_flips_low_bit() {
        assert_eq!(xor_bytes(b"Hello", &[1]), Some(b"Idmmn".to_vec()));
    }

    #[test]
    fn applying_the_same_key_twice_restores_data() {
        let data = b"binary \x00\xff data";
        let once = xor_bytes(data, b"secret").unwrap();
        assert_eq!(xor_bytes(&once, b"secret").as_deref(), Some(&data[..]));
    }

    #[test]
    fn key_longer_than_data_uses_a_prefix() {
        assert_eq!(xor_bytes(b"ab", b"xyz"), Some(vec![0x19, 0x1b]));
    }

    #[test]
    fn empty_data_gives_empty_output() {
        assert_eq!(xor_bytes(&[], b"key"), Some(Vec::new()));
    }

    #[test]
    fn empty_key_is_rejected() {
        assert_eq!(xor_bytes(b"data", &[]), None);
    }
}
