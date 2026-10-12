//! Coin change: counting ways.

/// Returns the number of distinct multisets of `coins` that sum to `amount`.
///
/// Coins may be used any number of times, and the order of coins does not matter.
pub fn coin_change_ways(coins: &[usize], amount: usize) -> u64 {
    // ways[a] = number of combinations of the coins processed so far that sum to a.
    let mut ways = vec![0u64; amount + 1];
    ways[0] = 1;
    for &coin in coins {
        // Forward sweep allows the same coin to be reused.
        for a in coin..=amount {
            ways[a] += ways[a - coin];
        }
    }
    ways[amount]
}
