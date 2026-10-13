//! Population count.

/// Returns the number of set bits in `x`.
pub fn popcount(mut x: u64) -> u32 {
    let mut count = 0;
    while x != 0 {
        // Clearing the lowest set bit removes exactly one bit per iteration.
        x &= x - 1;
        count += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_known_values() {
        assert_eq!(popcount(0), 0);
        assert_eq!(popcount(1), 1);
        assert_eq!(popcount(0b1011), 3);
        assert_eq!(popcount(u64::MAX), 64);
        assert_eq!(popcount(1 << 63), 1);
    }

    #[test]
    fn single_bits_each_count_one() {
        for i in 0..64 {
            assert_eq!(popcount(1u64 << i), 1, "bit {i}");
        }
    }

    #[test]
    fn clearing_lowest_bit_reduces_count_by_one() {
        let x = 0b1011_0100u64;
        assert_eq!(popcount(x & (x - 1)), popcount(x) - 1);
    }

    #[test]
    fn matches_std_count_ones_on_pseudo_random_values() {
        let mut seed: u64 = 3;
        for _ in 0..1000 {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            assert_eq!(popcount(seed), seed.count_ones());
        }
    }
}
