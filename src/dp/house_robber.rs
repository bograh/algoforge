//! House robber.
//!
//! Houses sit in a row and two neighbours cannot both be robbed. Scanning left to
//! right, only two totals matter at each house: the best haul whose last house
//! was robbed, and the best haul whose last house was skipped. Each house
//! extends the skipped total, and the robbed total is then replaced by whichever
//! is larger. The ring variant reduces to two linear problems, dropping either
//! the first or the last house.
//!
//! - Time: O(n)
//! - Space: O(1)
//! - Empty input yields 0, since robbing nothing is always allowed

/// Returns the largest total of values that no two adjacent entries share.
///
/// # Examples
///
/// ```
/// use algoforge::dp::house_robber::max_loot;
///
/// assert_eq!(max_loot(&[2, 7, 9, 3, 1]), 12);
/// assert_eq!(max_loot(&[]), 0);
/// ```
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

/// Returns the largest total when the houses form a ring, so the first and last
/// houses are also neighbours.
///
/// Either the first house or the last house must be skipped, so the answer is
/// the better of the two linear problems that remain.
///
/// # Examples
///
/// ```
/// use algoforge::dp::house_robber::max_loot_circular;
///
/// assert_eq!(max_loot_circular(&[2, 3, 2]), 3);
/// assert_eq!(max_loot_circular(&[7]), 7);
/// ```
pub fn max_loot_circular(values: &[u64]) -> u64 {
    match values {
        [] => 0,
        [only] => *only,
        _ => max_loot(&values[1..]).max(max_loot(&values[..values.len() - 1])),
    }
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

    #[test]
    fn circular_empty_and_single() {
        assert_eq!(max_loot_circular(&[]), 0);
        assert_eq!(max_loot_circular(&[7]), 7);
    }

    #[test]
    fn circular_first_and_last_are_neighbours() {
        // Robbing both ends (2 + 2) is not allowed in a ring.
        assert_eq!(max_loot_circular(&[2, 3, 2]), 3);
        assert_eq!(max_loot_circular(&[1, 2, 3, 1]), 4);
    }

    #[test]
    fn circular_can_take_both_ends_when_not_adjacent() {
        assert_eq!(max_loot_circular(&[200, 3, 140, 20, 10]), 340);
    }
}
