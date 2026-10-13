//! Hamming distance.

/// Counts the number of bit positions at which two `u64` values differ.
pub fn hamming_distance(a: u64, b: u64) -> u32 {
    let mut diff = a ^ b;
    let mut count = 0;
    while diff != 0 {
        diff &= diff - 1;
        count += 1;
    }
    count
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
}
