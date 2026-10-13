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
