//! House robber.

/// Returns the largest total of values that no two adjacent entries share.
pub fn max_loot(values: &[u64]) -> u64 {
    // `taken` is the best total whose last house was robbed, `skipped` the best
    // total whose last house was left alone.
    let mut taken = 0;
    let mut skipped = 0;
    for &value in values {
        let next_taken = skipped + value;
        skipped = taken.max(skipped);
        taken = next_taken;
    }
    taken.max(skipped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_street_yields_nothing() {
        assert_eq!(max_loot(&[]), 0);
    }

    #[test]
    fn single_house() {
        assert_eq!(max_loot(&[5]), 5);
    }

    #[test]
    fn classic_examples() {
        assert_eq!(max_loot(&[1, 2, 3, 1]), 4);
        assert_eq!(max_loot(&[2, 7, 9, 3, 1]), 12);
    }

    #[test]
    fn two_houses_take_the_larger() {
        assert_eq!(max_loot(&[9, 4]), 9);
        assert_eq!(max_loot(&[4, 9]), 9);
    }

    #[test]
    fn equal_values_take_every_other_house() {
        assert_eq!(max_loot(&[4, 4, 4, 4, 4]), 12);
    }
}
