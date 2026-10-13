//! One-time pad: XOR a message with a key of at least the same length.
//!
//! A one-time pad combines each message byte with a key byte using XOR. When the
//! key is truly random, as long as the message, and never reused, the ciphertext
//! reveals nothing about the plaintext. Because XOR is its own inverse, the same
//! operation encrypts and decrypts. `apply_pad` is the stateless primitive.
//! `OneTimePad` tracks which key bytes have been used so a key cannot be reused
//! by accident.
//!
//! The key generation and secure storage are the caller's job. This module only
//! performs the XOR and the bookkeeping.
//!
//! - Time: O(n) for a message of n bytes
//! - Space: O(n) for the output

/// XORs `data` with the matching prefix of `pad`.
///
/// Encryption and decryption are the same operation. Returns `None` if `pad`
/// is shorter than `data`.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::one_time_pad::apply_pad;
///
/// let key = [0x12, 0x34];
/// let cipher = apply_pad(b"HI", &key).unwrap();
/// assert_eq!(apply_pad(&cipher, &key).unwrap(), b"HI".to_vec());
/// ```
pub fn apply_pad(data: &[u8], pad: &[u8]) -> Option<Vec<u8>> {
    if pad.len() < data.len() {
        return None;
    }
    Some(data.iter().zip(pad).map(|(d, k)| d ^ k).collect())
}

/// A pad that hands out each key byte at most once.
///
/// Reusing key bytes breaks the one-time pad, so `apply` consumes the bytes it
/// uses and refuses to run when too few remain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OneTimePad {
    pad: Vec<u8>,
    offset: usize,
}

impl OneTimePad {
    /// Wraps `pad`. Key bytes are used in order from the start.
    pub fn new(pad: Vec<u8>) -> Self {
        Self { pad, offset: 0 }
    }

    /// Number of key bytes that have not been used yet.
    pub fn remaining(&self) -> usize {
        self.pad.len() - self.offset
    }

    /// XORs `data` with the next unused key bytes and consumes them.
    ///
    /// Returns `None` and consumes nothing if fewer than `data.len()` bytes remain.
    pub fn apply(&mut self, data: &[u8]) -> Option<Vec<u8>> {
        let key = self.pad.get(self.offset..self.offset + data.len())?;
        let out = apply_pad(data, key)?;
        self.offset += data.len();
        Some(out)
    }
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

    #[test]
    fn pad_bytes_are_consumed_and_never_reused() {
        let mut pad = OneTimePad::new(vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(pad.apply(b"ab"), Some(vec![b'a' ^ 1, b'b' ^ 2]));
        assert_eq!(pad.apply(b"cd"), Some(vec![b'c' ^ 3, b'd' ^ 4]));
        assert_eq!(pad.remaining(), 2);
    }

    #[test]
    fn exhausted_pad_refuses_and_keeps_its_state() {
        let mut pad = OneTimePad::new(vec![9, 9]);
        assert_eq!(pad.apply(b"toolong"), None);
        assert_eq!(pad.remaining(), 2);
        assert!(pad.apply(b"ok").is_some());
        assert_eq!(pad.remaining(), 0);
    }
}
