//! Hamming distance.
//!
//! The Hamming distance between two equal-length bit patterns is the number of
//! positions at which they differ. For integers it is the population count of
//! `a ^ b`, because XOR sets exactly the bits that differ. The loop clears the
//! lowest set bit on each iteration (`diff &= diff - 1`), so it runs once per
//! differing bit rather than once per bit position.
//!
//! - Time: O(d) for `hamming_distance`, where d is the number of differing
//!   bits (at most 64). O(n) for `hamming_distance_bytes` over n bytes.
//! - Space: O(1)

/// Counts the number of bit positions at which two `u64` values differ.
///
/// # Examples
///
/// ```
/// use algoforge::bits::hamming_distance::hamming_distance;
///
/// assert_eq!(hamming_distance(0b1011_1001, 0b1001_0001), 2);
/// ```
pub fn hamming_distance(a: u64, b: u64) -> u32 {
    let mut diff = a ^ b;
    let mut count = 0;
    while diff != 0 {
        diff &= diff - 1;
        count += 1;
    }
    count
}

/// Sums the bit differences between two byte slices of equal length.
///
/// Returns `None` if the slices differ in length.
///
/// # Examples
///
/// ```
/// use algoforge::bits::hamming_distance::hamming_distance_bytes;
///
/// // Three characters differ, by 2 + 3 + 4 bits.
/// let distance = hamming_distance_bytes(b"karolin", b"kathrin");
/// assert_eq!(distance, Some(9));
/// assert_eq!(hamming_distance_bytes(b"ab", b"a"), None);
/// ```
pub fn hamming_distance_bytes(a: &[u8], b: &[u8]) -> Option<usize> {
    if a.len() != b.len() {
        return None;
    }
    let total = a
        .iter()
        .zip(b)
        .map(|(x, y)| (x ^ y).count_ones() as usize)
        .sum::<usize>();
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_values_have_zero_distance() {
        assert_eq!(hamming_distance(0, 0), 0);
        assert_eq!(hamming_distance(0xDEAD_BEEF, 0xDEAD_BEEF), 0);
    }

    #[test]
    fn counts_single_bit_difference() {
        assert_eq!(hamming_distance(0b1000, 0b0000), 1);
        assert_eq!(hamming_distance(u64::MAX, u64::MAX - 1), 1);
    }

    #[test]
    fn counts_all_differing_bits() {
        assert_eq!(hamming_distance(0, u64::MAX), 64);
    }

    #[test]
    fn is_symmetric() {
        let a = 0b1011_0010;
        let b = 0b0110_1100;
        assert_eq!(hamming_distance(a, b), hamming_distance(b, a));
        assert_eq!(hamming_distance(a, b), 6);
    }

    #[test]
    fn bytes_sum_bit_differences() {
        let a = [0b1111_0000u8, 0x00, 0xFF];
        let b = [0b0000_1111u8, 0x01, 0x00];
        assert_eq!(hamming_distance_bytes(&a, &b), Some(8 + 1 + 8));
    }

    #[test]
    fn bytes_reject_length_mismatch() {
        assert_eq!(hamming_distance_bytes(&[1, 2], &[1]), None);
    }

    #[test]
    fn empty_bytes_have_zero_distance() {
        assert_eq!(hamming_distance_bytes(&[], &[]), Some(0));
    }
}
