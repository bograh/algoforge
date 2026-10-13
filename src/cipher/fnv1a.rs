//! 32-bit FNV-1a hash.
//!
//! Fowler-Noll-Vo hashes are simple, fast, non-cryptographic functions. The
//! "1a" variant XORs each byte into the state before multiplying by the prime,
//! which spreads the input bits better than XOR-after-multiply. Both the
//! offset basis and the prime are fixed constants for 32-bit output:
//! `0x811c9dc5` and `16777619` (`0x01000193`).
//!
//! Each byte costs one XOR and one multiplication, and the multiplication
//! wraps modulo 2^32. The state is a single `u32`, so [`Fnv1a`] can hash data
//! as it arrives. The hash is not secure: it can be inverted and has many easy
//! collisions, so keep it away from places where an attacker picks the input,
//! such as hash tables exposed to untrusted keys.
//!
//! - Time: O(n) for n bytes
//! - Space: O(1)

const OFFSET_BASIS: u32 = 0x811C_9DC5;
const PRIME: u32 = 0x0100_0193;

/// Computes the 32-bit FNV-1a hash of `data`.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::fnv1a::hash32;
///
/// assert_eq!(hash32(b"foobar"), 0xBF9C_F968);
/// ```
pub fn hash32(data: &[u8]) -> u32 {
    let mut hasher = Fnv1a::new();
    hasher.update(data);
    hasher.finish()
}

/// Incremental FNV-1a state, for data that arrives in pieces.
///
/// # Examples
///
/// ```
/// use algoforge::cipher::fnv1a::{hash32, Fnv1a};
///
/// let mut hasher = Fnv1a::new();
/// hasher.update(b"foo");
/// hasher.update(b"bar");
/// assert_eq!(hasher.finish(), hash32(b"foobar"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fnv1a {
    state: u32,
}

impl Fnv1a {
    /// Starts a new hash at the FNV offset basis.
    pub fn new() -> Self {
        Fnv1a {
            state: OFFSET_BASIS,
        }
    }

    /// Feeds `data` into the hash.
    pub fn update(&mut self, data: &[u8]) {
        for &byte in data {
            self.state ^= u32::from(byte);
            self.state = self.state.wrapping_mul(PRIME);
        }
    }

    /// Returns the hash of everything fed in so far.
    pub fn finish(&self) -> u32 {
        self.state
    }
}

impl Default for Fnv1a {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_gives_offset_basis() {
        assert_eq!(hash32(b""), 0x811C_9DC5);
    }

    #[test]
    fn single_byte_vector() {
        assert_eq!(hash32(b"a"), 0xE40C_292C);
    }

    #[test]
    fn word_vector() {
        assert_eq!(hash32(b"foobar"), 0xBF9C_F968);
    }

    #[test]
    fn order_matters() {
        assert_ne!(hash32(b"ab"), hash32(b"ba"));
    }

    #[test]
    fn long_input_wraps_without_panicking() {
        let data = vec![0xABu8; 1 << 16];
        assert_eq!(hash32(&data), hash32(&data.clone()));
    }

    #[test]
    fn streaming_matches_one_shot() {
        let mut hasher = Fnv1a::default();
        hasher.update(b"foo");
        hasher.update(b"");
        hasher.update(b"bar");
        assert_eq!(hasher.finish(), hash32(b"foobar"));
    }
}
