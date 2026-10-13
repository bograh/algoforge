//! Gray code.
//!
//! A Gray code orders binary numbers so that successive values differ in exactly
//! one bit. This avoids glitches when a counter's bits change at slightly different
//! times, for example in rotary encoders. The reflected binary code is built from
//! `g = n XOR (n >> 1)`; decoding is the inverse, a running XOR of higher bits.
//!
//! - Time: O(log w) per conversion for a w-bit word (the decode loop has 6 steps)
//! - Space: O(1)
/// Returns the Gray code of `n`.
///
/// # Examples
///
/// ```
/// use algoforge::bits::gray_code::{gray_decode, gray_encode};
///
/// assert_eq!(gray_encode(4), 6);
/// assert_eq!(gray_decode(6), 4);
/// ```
pub fn gray_encode(n: u64) -> u64 {
    n ^ (n >> 1)
}

/// Returns the value whose Gray code is `g`.
pub fn gray_decode(g: u64) -> u64 {
    // Each step folds in the bits shifted down by the step size.
    let mut n = g;
    let mut shift = 1;
    while shift < 64 {
        n ^= n >> shift;
        shift <<= 1;
    }
    n
}

/// Returns the Gray codes for all `bits`-bit values, in order, or `None` when
/// `bits` is more than 20 (the sequence would be too large to build).
///
/// # Examples
///
/// ```
/// use algoforge::bits::gray_code::gray_sequence;
///
/// assert_eq!(gray_sequence(2), Some(vec![0, 1, 3, 2]));
/// ```
pub fn gray_sequence(bits: u32) -> Option<Vec<u64>> {
    if bits > 20 {
        return None;
    }
    Some((0..1u64 << bits).map(gray_encode).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_bit_sequence() {
        let codes: Vec<u64> = (0..8).map(gray_encode).collect();
        assert_eq!(codes, [0, 1, 3, 2, 6, 7, 5, 4]);
    }

    #[test]
    fn decode_inverts_encode() {
        for n in (0..10_000u64).chain([u64::MAX, 1 << 63, u64::MAX / 3]) {
            assert_eq!(gray_decode(gray_encode(n)), n, "n = {n}");
        }
    }

    #[test]
    fn consecutive_codes_differ_in_one_bit() {
        for n in 0..5_000u64 {
            let diff = gray_encode(n) ^ gray_encode(n + 1);
            assert_eq!(diff.count_ones(), 1, "n = {n}");
        }
    }

    #[test]
    fn zero_maps_to_zero() {
        assert_eq!(gray_encode(0), 0);
        assert_eq!(gray_decode(0), 0);
    }
    #[test]
    fn sequence_is_a_permutation_with_single_bit_steps() {
        let seq = gray_sequence(5).expect("small width");
        assert_eq!(seq.len(), 32);
        let mut sorted = seq.clone();
        sorted.sort();
        assert_eq!(sorted, (0..32).collect::<Vec<u64>>());
        for pair in seq.windows(2) {
            assert_eq!((pair[0] ^ pair[1]).count_ones(), 1);
        }
    }

    #[test]
    fn wide_sequences_are_refused() {
        assert_eq!(gray_sequence(21), None);
        assert_eq!(gray_sequence(0), Some(vec![0]));
    }
}
