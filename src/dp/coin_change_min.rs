//! Coin change: minimum number of coins.

/// Returns the fewest coins from `coins` that sum to `amount`, or `None` if impossible.
///
/// Coins may be used any number of times.
pub fn coin_change_min(coins: &[usize], amount: usize) -> Option<usize> {
    // best[a] = fewest coins that sum to a, or None if a cannot be made.
    let mut best: Vec<Option<usize>> = vec![None; amount + 1];
    best[0] = Some(0);
    for a in 1..=amount {
        for &coin in coins {
            if coin == 0 || coin > a {
                continue;
            }
            if let Some(prev) = best[a - coin] {
                let candidate = prev + 1;
                best[a] = Some(match best[a] {
                    Some(current) => current.min(candidate),
                    None => candidate,
                });
            }
        }
    }
    best[amount]
}

/// Like [`coin_change_min`], but returns the coins themselves in ascending order.
pub fn coin_change_min_coins(_coins: &[usize], _amount: usize) -> Option<Vec<usize>> {
    todo!()
}
