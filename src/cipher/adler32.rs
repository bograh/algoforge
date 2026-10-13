//! Adler-32 checksum as used by zlib (RFC 1950).

const MOD: u32 = 65521;

/// Computes the Adler-32 checksum of `data`.
pub fn checksum(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + u32::from(byte)) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}
