//! DJB2 string hash by Daniel J. Bernstein.

const SEED: u32 = 5381;

/// Computes the DJB2 hash of `data`, starting from 5381.
pub fn hash(data: &[u8]) -> u32 {
    data.iter().fold(SEED, |h, &byte| {
        h.wrapping_mul(33).wrapping_add(u32::from(byte))
    })
}
