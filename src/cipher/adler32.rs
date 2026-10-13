//! Adler-32 checksum as used by zlib (RFC 1950).

const MOD: u32 = 65521;
/// Bytes processed between reductions. Keeps both sums inside `u32`:
/// with sums starting below `MOD`, the worst case is about 4.22e9 for `b`.
const CHUNK: usize = 5500;

/// Computes the Adler-32 checksum of `data`.
pub fn checksum(data: &[u8]) -> u32 {
    let mut hasher = Adler32::new();
    hasher.update(data);
    hasher.finish()
}

/// Incremental Adler-32 state, for data that arrives in pieces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Adler32 {
    a: u32,
    b: u32,
}

impl Adler32 {
    /// Starts a new checksum, equal to the checksum of empty input.
    pub fn new() -> Self {
        Adler32 { a: 1, b: 0 }
    }

    /// Adds `data` to the checksum.
    pub fn update(&mut self, data: &[u8]) {
        for chunk in data.chunks(CHUNK) {
            for &byte in chunk {
                self.a += u32::from(byte);
                self.b += self.a;
            }
            self.a %= MOD;
            self.b %= MOD;
        }
    }

    /// Returns the checksum of everything added so far.
    pub fn finish(&self) -> u32 {
        (self.b << 16) | self.a
    }
}

impl Default for Adler32 {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference implementation that reduces after every byte.
    fn naive(data: &[u8]) -> u32 {
        let (mut a, mut b) = (1u32, 0u32);
        for &x in data {
            a = (a + u32::from(x)) % MOD;
            b = (b + a) % MOD;
        }
        (b << 16) | a
    }

    #[test]
    fn matches_wikipedia_example() {
        assert_eq!(checksum(b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn empty_input_is_one() {
        assert_eq!(checksum(b""), 1);
    }

    #[test]
    fn single_and_short_inputs() {
        assert_eq!(checksum(b"a"), 0x0062_0062);
        assert_eq!(checksum(b"abc"), 0x024D_0127);
    }

    #[test]
    fn check_string_value() {
        assert_eq!(checksum(b"123456789"), 0x091E_01DE);
    }

    #[test]
    fn changes_when_order_changes() {
        assert_ne!(checksum(b"ab"), checksum(b"ba"));
    }

    #[test]
    fn streaming_matches_one_shot() {
        let data: Vec<u8> = (0..20_000u32).map(|i| (i * 31 % 251) as u8).collect();
        let mut hasher = Adler32::default();
        for piece in data.chunks(777) {
            hasher.update(piece);
        }
        assert_eq!(hasher.finish(), checksum(&data));
    }

    #[test]
    fn long_runs_of_max_bytes_do_not_overflow() {
        let data = vec![0xFFu8; 100_000];
        assert_eq!(checksum(&data), naive(&data));
        assert_eq!(checksum(&data), 0x149A_302C);
    }
}
