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

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic key bytes from a fixed-seed linear congruential generator.
    fn pseudo_random_key(len: usize, mut seed: u64) -> Vec<u8> {
        (0..len)
            .map(|_| {
                seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                (seed >> 56) as u8
            })
            .collect()
    }

    #[test]
    fn round_trip_restores_the_message() {
        let message = b"attack at dawn";
        let key = pseudo_random_key(message.len(), 42);
        let cipher = apply_pad(message, &key).unwrap();
        assert_eq!(apply_pad(&cipher, &key).unwrap(), message.to_vec());
    }

    #[test]
    fn known_xor_vector() {
        let out = apply_pad(&[0x00, 0xff], &[0xff, 0xff]).unwrap();
        assert_eq!(out, vec![0xff, 0x00]);
    }

    #[test]
    fn ciphertext_differs_from_plaintext_under_a_nonzero_key() {
        let message = b"hello";
        let key = pseudo_random_key(message.len(), 7);
        let cipher = apply_pad(message, &key).unwrap();
        assert_ne!(cipher.as_slice(), message.as_slice());
    }

    #[test]
    fn short_pad_is_rejected() {
        assert_eq!(apply_pad(b"hello", b"abc"), None);
    }

    #[test]
    fn empty_message_gives_empty_output() {
        assert_eq!(apply_pad(&[], &[1, 2, 3]), Some(Vec::new()));
    }

    #[test]
    fn longer_pad_is_truncated_to_message_length() {
        let out = apply_pad(&[0x0f], &[0xf0, 0xaa, 0x55]).unwrap();
        assert_eq!(out, vec![0xff]);
    }
}
