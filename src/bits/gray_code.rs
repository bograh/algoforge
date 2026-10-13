//! Gray code.

/// Returns the Gray code of `n`.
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
}
